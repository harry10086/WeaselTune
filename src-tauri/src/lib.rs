pub mod detector;
pub mod deployer;
pub mod backup;
pub mod patcher;
pub mod phrases;
pub mod sync;
pub mod schema_store;
pub mod updater;

use detector::{inspect_environment, EnvironmentStatus};
use deployer::{trigger_deploy, DeployResult};
use backup::{create_snapshot, list_snapshots, restore_snapshot, compare_diff, BackupSnapshot, DiffItem};
use patcher::{load_unified_config, save_unified_config, save_weasel_config, UnifiedFullConfig};
use phrases::{read_custom_phrases, save_custom_phrases as save_phrases_impl, CustomPhraseItem};
use sync::{
    read_installation_sync_config, save_installation_sync_config,
    trigger_rime_sync as run_rime_sync, RimeSyncConfig,
};

#[tauri::command]
fn get_system_applications() -> Vec<detector::SystemAppItem> {
    detector::detect_system_applications()
}

#[tauri::command]
fn get_environment_status() -> EnvironmentStatus {
    inspect_environment()
}

#[tauri::command]
fn get_full_config(user_dir: String) -> UnifiedFullConfig {
    load_unified_config(&user_dir)
}

#[tauri::command]
async fn save_config_and_deploy(
    user_dir: String,
    mut config: UnifiedFullConfig,
    auto_deploy: bool,
    only_weasel: Option<bool>,
) -> Result<DeployResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let weasel_only = only_weasel.unwrap_or(false);

        // 1. 自动写入备份快照
        let _ = create_snapshot(&user_dir, Some("auto_save"));

        if weasel_only {
            // 仅保存 weasel.custom.yaml（皮肤/字体/布局/专属应用规则），不重写 default.custom.yaml 或任何方案 *.custom.yaml
            save_weasel_config(&user_dir, &config)?;
        } else {
            // 关键保护：打字统计的开关由 StatsView 独立管理。
            // 如果当前磁盘上已经开启了打字统计（lua_file 存在且补丁已注入），
            // 而前端传入的 config.rime_ice_toggles.enable_typing_stats 因未同步仍为 false，
            // 则保留已开启状态，防止保存外观/按键等常规配置时意外将打字统计滤镜抹除！
            let current_disk = load_unified_config(&user_dir);
            if current_disk.rime_ice_toggles.enable_typing_stats && !config.rime_ice_toggles.enable_typing_stats {
                config.rime_ice_toggles.enable_typing_stats = true;
            }

            // 2. 安全写入 patch 补丁文件
            save_unified_config(&user_dir, config)?;
        }

        // 3. 按需触发静默重新部署
        if auto_deploy {
            let res = trigger_deploy(None);
            Ok(res)
        } else {
            Ok(DeployResult {
                success: true,
                message: if weasel_only {
                    "外观与应用规则已保存至 weasel.custom.yaml（未触碰方案补丁，未触发重新部署）".to_string()
                } else {
                    "配置已保存至补丁文件（未触发重新部署）".to_string()
                },
                deployer_used: String::new(),
            })
        }
    }).await.map_err(|e| format!("执行保存与部署任务失败: {}", e))?
}

#[tauri::command]
async fn trigger_weasel_deploy(deployer_path: Option<String>) -> DeployResult {
    tauri::async_runtime::spawn_blocking(move || {
        trigger_deploy(deployer_path)
    }).await.unwrap_or_else(|e| DeployResult {
        success: false,
        message: format!("部署任务调度异常: {}", e),
        deployer_used: String::new(),
    })
}

#[tauri::command]
fn get_custom_phrases(user_dir: String, file_name: Option<String>, schema_id: Option<String>) -> (Vec<CustomPhraseItem>, Vec<String>, String) {
    read_custom_phrases(&user_dir, file_name.as_deref(), schema_id.as_deref())
}

#[tauri::command]
fn save_phrases(user_dir: String, items: Vec<CustomPhraseItem>, file_name: Option<String>, schema_id: Option<String>) -> Result<String, String> {
    let _ = create_snapshot(&user_dir, Some("before_phrases_save"));
    save_phrases_impl(&user_dir, items, file_name.as_deref(), schema_id.as_deref())
}

#[tauri::command]
fn get_phrase_files_status(user_dir: String, schema_id: Option<String>) -> Vec<phrases::PhraseFileInfo> {
    phrases::list_phrase_files_info(&user_dir, schema_id.as_deref().unwrap_or(""))
}

#[tauri::command]
fn list_backup_snapshots(user_dir: String) -> Vec<BackupSnapshot> {
    list_snapshots(&user_dir)
}

#[tauri::command]
async fn restore_backup_snapshot(
    user_dir: String,
    snapshot_id: String,
    auto_deploy: Option<bool>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let msg = restore_snapshot(&user_dir, &snapshot_id)?;
        if auto_deploy.unwrap_or(true) {
            let dep = trigger_deploy(None);
            if dep.success {
                Ok(format!("{}，并已自动重新部署生效", msg))
            } else {
                Ok(format!("{}（自动重新部署提示：{}）", msg, dep.message))
            }
        } else {
            Ok(msg)
        }
    })
    .await
    .map_err(|e| format!("执行备份恢复任务失败: {}", e))?
}

#[tauri::command]
fn get_snapshot_diff(user_dir: String, snapshot_id: String) -> Vec<DiffItem> {
    compare_diff(&user_dir, &snapshot_id)
}

#[tauri::command]
fn create_manual_backup(user_dir: String, note: Option<String>) -> Result<String, String> {
    create_snapshot(&user_dir, note.as_deref())
}

#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err(format!("路径不存在: {}", path));
    }
    if p.is_file() {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", path))
            .spawn()
            .map_err(|e| format!("打开资源管理器失败: {}", e))?;
    } else {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("打开资源管理器失败: {}", e))?;
    }
    Ok(())
}

#[tauri::command]
fn open_file_in_editor(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err(format!("文件不存在: {}", path));
    }
    let mut cmd = std::process::Command::new("cmd");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW: 避免黑色 cmd 窗口闪烁
    }
    cmd.args(["/C", "start", "", &path])
        .spawn()
        .map_err(|e| format!("启动系统编辑器失败: {}", e))?;
    Ok(())
}

#[tauri::command]
fn open_backups_folder(user_dir: String) -> Result<(), String> {
    let backups_dir = backup::get_backups_dir(&user_dir);
    if !backups_dir.exists() {
        let _ = std::fs::create_dir_all(&backups_dir);
    }
    std::process::Command::new("explorer")
        .arg(backups_dir.to_string_lossy().to_string())
        .spawn()
        .map_err(|e| format!("打开备份目录失败: {}", e))?;
    Ok(())
}

#[tauri::command]
fn get_installed_dicts(user_dir: String) -> Vec<patcher::DictFileInfo> {
    patcher::scan_installed_dicts(&user_dir)
}

#[tauri::command]
fn get_system_fonts() -> Vec<String> {
    patcher::enumerate_system_fonts()
}

#[tauri::command]
fn get_schema_features(user_dir: String, schema_id: String) -> Vec<patcher::SchemeFeatureItem> {
    patcher::detect_schema_features(&user_dir, &schema_id)
}

#[tauri::command]
fn get_schema_dict_mounts(user_dir: String, schema_id: String) -> patcher::SchemaDictMountsInfo {
    patcher::detect_schema_dict_mounts(&user_dir, &schema_id)
}

#[tauri::command]
fn toggle_dict_mount_table(user_dir: String, schema_id: String, table_name: String, enabled: bool) -> Result<patcher::SchemaDictMountsInfo, String> {
    patcher::toggle_dict_mount_table(&user_dir, &schema_id, &table_name, enabled)
}

#[tauri::command]
fn get_schema_state_config(user_dir: String, schema_id: String) -> patcher::SchemaStateConfig {
    patcher::get_schema_toggles_and_fuzzy(&user_dir, &schema_id)
}

#[tauri::command]
fn get_sync_config(user_dir: String) -> RimeSyncConfig {
    read_installation_sync_config(&user_dir)
}

#[tauri::command]
fn save_sync_config(user_dir: String, config: RimeSyncConfig) -> Result<(), String> {
    save_installation_sync_config(&user_dir, &config)
}

#[tauri::command]
async fn trigger_rime_sync(deployer_path: Option<String>) -> DeployResult {
    tauri::async_runtime::spawn_blocking(move || {
        run_rime_sync(deployer_path)
    }).await.unwrap_or_else(|e| DeployResult {
        success: false,
        message: format!("同步任务调度异常: {}", e),
        deployer_used: String::new(),
    })
}

#[tauri::command]
fn pick_sync_folder() -> Result<Option<String>, String> {
    sync::pick_sync_folder()
}

#[tauri::command]
fn get_default_preset_schemes(user_dir: String) -> Vec<patcher::ColorSchemeItem> {
    patcher::load_preset_color_schemes(&user_dir)
}

#[tauri::command]
fn import_custom_dict(user_dir: String) -> Result<Option<patcher::CustomDictItem>, String> {
    patcher::import_dict_file_dialog(&user_dir)
}

#[tauri::command]
fn create_empty_custom_dict(user_dir: String, name: String) -> Result<patcher::CustomDictItem, String> {
    patcher::create_empty_dict(&user_dir, &name)
}

#[tauri::command]
fn delete_custom_dict(user_dir: String, file_name: String) -> Result<(), String> {
    patcher::delete_custom_dict_file(&user_dir, &file_name)
}

#[tauri::command]
fn parse_color_scheme_yaml(yaml_str: String) -> Result<patcher::ColorSchemeItem, String> {
    patcher::parse_color_scheme_yaml(&yaml_str)
}

fn resolve_actual_user_dir(user_dir: Option<&str>) -> Result<String, String> {
    if let Some(d) = user_dir {
        if !d.trim().is_empty() {
            return Ok(d.trim().to_string());
        }
    }
    let (_, detected_user_dir, _) = detector::detect_weasel_paths();
    if let Some(d) = detected_user_dir {
        return Ok(d);
    }
    #[cfg(windows)]
    {
        let appdata = std::env::var("APPDATA").map_err(|_| "无法定位 Rime 用户目录或 APPDATA".to_string())?;
        Ok(std::path::PathBuf::from(appdata).join("Rime").to_string_lossy().to_string())
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").map_err(|_| "无法定位用户 HOME 目录".to_string())?;
        Ok(std::path::PathBuf::from(home).join("Library/Rime").to_string_lossy().to_string())
    }
    #[cfg(target_os = "linux")]
    {
        let home = std::env::var("HOME").map_err(|_| "无法定位用户 HOME 目录".to_string())?;
        let candidates = [
            std::path::PathBuf::from(&home).join(".local/share/fcitx5/rime"),
            std::path::PathBuf::from(&home).join(".config/fcitx5/rime"),
            std::path::PathBuf::from(&home).join(".config/ibus/rime"),
        ];
        let p = candidates.into_iter().find(|p| p.exists()).unwrap_or_else(|| {
            std::path::PathBuf::from(home).join(".local/share/fcitx5/rime")
        });
        Ok(p.to_string_lossy().to_string())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        Err("未知系统平台，无法定位 Rime 用户目录".to_string())
    }
}

#[derive(serde::Serialize)]
pub struct TypingStatsDay {
    pub date: String,
    pub chars: u64,
}

#[derive(serde::Serialize)]
pub struct TypingStatsStatus {
    pub enabled: bool,
    pub lua_installed: bool,
    pub data_exists: bool,
    pub total_chars: u64,
    pub file_path: String,
}

/// 读取输入法侧 `input_stats.lua` 写入的每日字数统计（只含日期与字数）。
#[tauri::command]
fn read_typing_stats(user_dir: Option<String>) -> Result<Vec<TypingStatsDay>, String> {
    let actual_dir = resolve_actual_user_dir(user_dir.as_deref())?;
    let path = std::path::Path::new(&actual_dir).join("typing_stats.jsonl");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("读取 typing_stats.jsonl 失败: {e}"))?;

    let mut daily: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let Some(date) = value.get("date").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(chars) = value.get("chars").and_then(|v| v.as_u64()) else {
            continue;
        };
        *daily.entry(date.to_string()).or_insert(0) += chars;
    }

    Ok(daily
        .into_iter()
        .map(|(date, chars)| TypingStatsDay { date, chars })
        .collect())
}

/// 查询打字统计模块的启用与数据状态
#[tauri::command]
fn get_typing_stats_status(user_dir: Option<String>) -> Result<TypingStatsStatus, String> {
    let actual_dir = resolve_actual_user_dir(user_dir.as_deref())?;
    let u_path = std::path::Path::new(&actual_dir);
    let lua_file = u_path.join("lua").join("input_stats.lua");
    let lua_installed = lua_file.exists();

    let stats_file = u_path.join("typing_stats.jsonl");
    let data_exists = stats_file.exists();

    let mut total_chars: u64 = 0;
    if data_exists {
        if let Ok(content) = std::fs::read_to_string(&stats_file) {
            for line in content.lines() {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(line.trim()) {
                    if let Some(chars) = value.get("chars").and_then(|v| v.as_u64()) {
                        total_chars += chars;
                    }
                }
            }
        }
    }

    let config = patcher::load_unified_config(&actual_dir);
    let enabled = config.rime_ice_toggles.enable_typing_stats;

    Ok(TypingStatsStatus {
        enabled,
        lua_installed,
        data_exists,
        total_chars,
        file_path: stats_file.to_string_lossy().to_string(),
    })
}

/// 一键开启或停用打字统计，自动维护 Lua 采集器与补丁，并静默重新部署
#[tauri::command]
async fn set_typing_stats_enabled(user_dir: Option<String>, enabled: bool) -> Result<DeployResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let actual_dir = resolve_actual_user_dir(user_dir.as_deref())?;

        // 1. 读取当前统一配置并修改开关
        let mut config = patcher::load_unified_config(&actual_dir);
        config.rime_ice_toggles.enable_typing_stats = enabled;

        // 2. 自动写入备份快照
        let _ = backup::create_snapshot(
            &actual_dir,
            Some(if enabled { "enable_typing_stats" } else { "disable_typing_stats" }),
        );

        // 3. 保存补丁并同步 Lua 文件
        patcher::save_unified_config(&actual_dir, config)?;

        // 4. 自动触发重新部署使之立即生效
        let res = deployer::trigger_deploy(None);
        Ok(res)
    })
    .await
    .map_err(|e| format!("调度打字统计切换任务失败: {e}"))?
}

#[tauri::command]
fn get_schema_store_catalog(user_dir: String) -> Vec<schema_store::SchemaStoreItem> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::get_catalog_with_local_state(&actual_dir)
}

#[tauri::command]
async fn check_schema_store_updates(
    user_dir: String,
    selected_variants: Option<std::collections::HashMap<String, String>>,
    only_item_id: Option<String>,
) -> Result<Vec<schema_store::SchemaStoreItem>, String> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::check_all_updates(&actual_dir, selected_variants, only_item_id).await
}

#[tauri::command]
async fn install_or_update_schema(
    app: tauri::AppHandle,
    user_dir: String,
    item_id: String,
    variant_id: Option<String>,
    mirror_prefix: Option<String>,
    auto_deploy: bool,
    clean_others: Option<bool>,
) -> Result<schema_store::SchemaInstallResult, String> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::install_or_update(
        &app,
        &actual_dir,
        &item_id,
        variant_id,
        mirror_prefix,
        auto_deploy,
        clean_others.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn uninstall_schema_store_item(
    user_dir: String,
    item_id: String,
    auto_deploy: bool,
) -> Result<schema_store::SchemaUninstallResult, String> {
    let actual_dir = if user_dir.trim().is_empty() {
        inspect_environment().rime_user_dir
    } else {
        user_dir
    };
    schema_store::uninstall_schema(&actual_dir, &item_id, auto_deploy).await
}

#[tauri::command]
async fn check_app_latest_release() -> Result<updater::AppLatestReleaseInfo, String> {
    updater::check_latest_release().await
}

#[tauri::command]
async fn download_and_apply_app_update(
    app: tauri::AppHandle,
    version_tag: String,
    mirror_prefix: Option<String>,
) -> Result<updater::AppUpdateResult, String> {
    updater::download_and_apply_update(&app, &version_tag, mirror_prefix.as_deref()).await
}

#[tauri::command]
fn validate_custom_lua_script(
    content: String,
    component_type: String,
) -> patcher::LuaValidationResult {
    patcher::validate_lua_script(&content, &component_type)
}

#[tauri::command]
fn read_custom_lua_script(user_dir: String, file_name: String) -> Result<String, String> {
    let actual_dir = resolve_actual_user_dir(Some(&user_dir))?;
    patcher::read_custom_lua_script(&actual_dir, &file_name)
}

#[tauri::command]
fn save_custom_lua_script(
    user_dir: String,
    name: String,
    content: String,
    component_type: String,
    enabled: bool,
    description: String,
) -> Result<patcher::CustomLuaScriptItem, String> {
    let actual_dir = resolve_actual_user_dir(Some(&user_dir))?;
    patcher::save_custom_lua_script(&actual_dir, &name, &content, &component_type, enabled, &description)
}

#[tauri::command]
fn delete_custom_lua_script(user_dir: String, file_name: String) -> Result<(), String> {
    let actual_dir = resolve_actual_user_dir(Some(&user_dir))?;
    patcher::delete_custom_lua_script(&actual_dir, &file_name)
}

#[tauri::command]
fn export_config_bundle(user_dir: String) -> Result<Option<backup::MigrationBundleResult>, String> {
    let actual_dir = resolve_actual_user_dir(Some(&user_dir))?;
    let Some(zip_path) = backup::pick_export_bundle_path()? else {
        return Ok(None);
    };
    let res = backup::export_migration_bundle(&actual_dir, std::path::Path::new(&zip_path))?;
    Ok(Some(res))
}

#[tauri::command]
fn import_config_bundle(user_dir: String) -> Result<Option<backup::MigrationBundleResult>, String> {
    let actual_dir = resolve_actual_user_dir(Some(&user_dir))?;
    let Some(zip_path) = backup::pick_import_bundle_path()? else {
        return Ok(None);
    };
    let res = backup::import_migration_bundle(&actual_dir, std::path::Path::new(&zip_path))?;
    Ok(Some(res))
}

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            updater::cleanup_old_update_artifacts();
            if let Some(window) = app.get_webview_window("main") {
                if let Some(icon) = app.default_window_icon() {
                    let _ = window.set_icon(icon.clone());
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_environment_status,
            get_system_applications,
            get_full_config,
            save_config_and_deploy,
            trigger_weasel_deploy,
            get_custom_phrases,
            save_phrases,
            list_backup_snapshots,
            restore_backup_snapshot,
            get_snapshot_diff,
            create_manual_backup,
            open_in_explorer,
            open_file_in_editor,
            open_backups_folder,
            get_installed_dicts,
            get_system_fonts,
            get_schema_features,
            get_schema_dict_mounts,
            toggle_dict_mount_table,
            get_schema_state_config,
            get_sync_config,
            save_sync_config,
            trigger_rime_sync,
            pick_sync_folder,
            get_default_preset_schemes,
            import_custom_dict,
            create_empty_custom_dict,
            delete_custom_dict,
            parse_color_scheme_yaml,
            get_phrase_files_status,
            read_typing_stats,
            get_typing_stats_status,
            set_typing_stats_enabled,
            get_schema_store_catalog,
            check_schema_store_updates,
            install_or_update_schema,
            uninstall_schema_store_item,
            check_app_latest_release,
            download_and_apply_app_update,
            validate_custom_lua_script,
            read_custom_lua_script,
            save_custom_lua_script,
            delete_custom_lua_script,
            export_config_bundle,
            import_config_bundle,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WeaselTune");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_environment_detection() {
        let env = inspect_environment();
        println!("Detected env: {:?}", env);
        assert!(env.weasel_installed);
        assert!(!env.rime_user_dir.is_empty());
        assert!(env.is_rime_ice_detected);
    }

    #[test]
    fn test_config_load() {
        let env = inspect_environment();
        let config = load_unified_config(&env.rime_user_dir);
        assert!(!config.preset_schemes.is_empty());
        assert!(config.style.page_size >= 3);
        assert!(!config.schemas.is_empty());
    }

    #[test]
    fn test_custom_phrase_read() {
        let env = inspect_environment();
        let (phrases, _, active_file) = read_custom_phrases(&env.rime_user_dir, None, Some(&env.active_schema_id));
        println!("Custom phrases count: {}, active file: {}", phrases.len(), active_file);
        let statuses = phrases::list_phrase_files_info(&env.rime_user_dir, &env.active_schema_id);
        assert_eq!(statuses.len(), 2);
    }

    #[test]
    fn test_backup_and_diff() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_env");
        let _ = std::fs::create_dir_all(&temp_dir);
        let sample_file = temp_dir.join("weasel.custom.yaml");
        let _ = std::fs::write(&sample_file, "patch:\n  style/page_size: 5\n");

        let snap_id = create_snapshot(temp_dir.to_str().unwrap(), Some("unit_test")).unwrap();
        let snaps = list_snapshots(temp_dir.to_str().unwrap());
        assert!(!snaps.is_empty());

        let diffs = compare_diff(temp_dir.to_str().unwrap(), &snap_id);
        assert!(diffs.is_empty()); // 此时无差异

        // 改变文件后比较
        let _ = std::fs::write(&sample_file, "patch:\n  style/page_size: 7\n");
        let diffs_after = compare_diff(temp_dir.to_str().unwrap(), &snap_id);
        assert_eq!(diffs_after.len(), 1);

        // 回滚
        let restore_res = restore_snapshot(temp_dir.to_str().unwrap(), &snap_id);
        assert!(restore_res.is_ok());

        let restored_content = std::fs::read_to_string(&sample_file).unwrap();
        assert!(restored_content.contains("page_size: 5"));

        // 清理
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_color_hex_formatting() {
        use patcher::to_weasel_hex_formatted;
        // ABGR / BGR: #RRGGBB -> 0xBBGGRR
        // Red #FF0000 -> 0x0000ff
        assert_eq!(to_weasel_hex_formatted("#FF0000", Some("abgr")), "0x0000ff");
        // Blue #0000FF -> 0xff0000
        assert_eq!(to_weasel_hex_formatted("#0000FF", Some("abgr")), "0xff0000");
        // Cool breeze back color #FBFBFF -> 0xfffbfb
        assert_eq!(to_weasel_hex_formatted("#FBFBFF", Some("abgr")), "0xfffbfb");
        // RGBA: #FF0000 -> 0xff0000
        assert_eq!(to_weasel_hex_formatted("#FF0000", Some("rgba")), "0xff0000");
    }

    #[test]
    fn test_is_scheme_modified() {
        use patcher::{is_scheme_modified, get_builtin_schemes};
        let defaults = get_builtin_schemes();
        let mut cool_breeze = defaults.iter().find(|s| s.id == "cool_breeze").unwrap().clone();
        
        // 初始未修改
        assert!(!is_scheme_modified(&cool_breeze, &defaults));

        // 修改文字颜色
        cool_breeze.text_color = "#00FF00".to_string();
        assert!(is_scheme_modified(&cool_breeze, &defaults));
    }

    #[test]
    fn test_sync_config_read_write() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_sync");
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        let initial_cfg = read_installation_sync_config(u_str);
        assert_eq!(initial_cfg.installation_id, "");
        assert_eq!(initial_cfg.sync_dir, "");

        let new_cfg = RimeSyncConfig {
            installation_id: "PC-Work".to_string(),
            sync_dir: "D:\\RimeSync".to_string(),
        };
        assert!(save_installation_sync_config(u_str, &new_cfg).is_ok());

        let loaded = read_installation_sync_config(u_str);
        assert_eq!(loaded.installation_id, "PC-Work");
        assert_eq!(loaded.sync_dir, "D:\\RimeSync");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_custom_dict_lifecycle() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_custom_dict");
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        // 1. 新建词库
        let res = patcher::create_empty_dict(u_str, "medical_terms");
        assert!(res.is_ok());
        let item = res.unwrap();
        assert_eq!(item.file_name, "medical_terms.dict.yaml");
        assert_eq!(item.name, "custom_dicts/medical_terms");
        assert!(std::path::Path::new(&item.full_path).exists());

        // 2. 扫描词库
        let list = patcher::scan_custom_dicts(u_str);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].file_name, "medical_terms.dict.yaml");

        // 3. 删除词库
        let del_res = patcher::delete_custom_dict_file(u_str, "medical_terms.dict.yaml");
        assert!(del_res.is_ok());
        assert!(!std::path::Path::new(&item.full_path).exists());

        let list_after = patcher::scan_custom_dicts(u_str);
        assert!(list_after.is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_parse_color_scheme_yaml() {
        let yaml_sample = r#"
    name: "抹茶/matcha"
    author: "AIME"
    color_format: argb
    back_color: 0xF5F4F9F1
    border_color: 0x1F4D7C0F
    preedit_back_color: 0x00000000
    text_color: 0xFF4D7C0F
    hilited_text_color: 0xFF365314
    hilited_back_color: 0x1F65A30D
    candidate_text_color: 0xFF1A2E05
    comment_text_color: 0xFF84A36B
    label_color: 0xFF9CB88A
    hilited_candidate_back_color: 0xFF4D7C0F
    hilited_candidate_text_color: 0xFFF7FEE7
    hilited_comment_text_color: 0xFFD9F99D
    hilited_candidate_label_color: 0xFFD9F99D
"#;
        let res = patcher::parse_color_scheme_yaml(yaml_sample);
        assert!(res.is_ok(), "Failed to parse: {:?}", res.err());
        let scheme = res.unwrap();
        assert_eq!(scheme.id, "matcha");
        assert_eq!(scheme.name, "抹茶/matcha");
        assert_eq!(scheme.author, "AIME");
        assert_eq!(scheme.color_format.as_deref(), Some("argb"));
        assert_eq!(scheme.back_color, "#F4F9F1");
        assert_eq!(scheme.text_color, "#4D7C0F");
        assert_eq!(scheme.candidate_text_color, "#1A2E05");
        assert_eq!(scheme.hilited_text_color, "#365314");
        assert_eq!(scheme.hilited_candidate_text_color, Some("#F7FEE7".to_string()));
        assert_eq!(scheme.hilited_candidate_back_color, Some("#4D7C0F".to_string()));
        assert_eq!(scheme.hilited_comment_text_color, Some("#D9F99D".to_string()));

        // Test missing color fields defaulting to black and white
        let minimal_yaml = r#"
name: "极简白"
author: "Tester"
"#;
        let min_res = patcher::parse_color_scheme_yaml(minimal_yaml);
        assert!(min_res.is_ok());
        let min_scheme = min_res.unwrap();
        assert_eq!(min_scheme.back_color, "#FFFFFF");
        assert_eq!(min_scheme.text_color, "#000000");

        // Test invalid yaml syntax
        let invalid = "name: [unclosed list";
        assert!(patcher::parse_color_scheme_yaml(invalid).is_err());
    }

    #[test]
    fn test_yaml_escape_and_quote_issue_1() {
        use patcher::{yaml_escape_str, validate_yaml};

        // 薄荷拼音中的复杂作者字段（含双引号，复现 Issue #1）
        let raw_author = r#"Mintimate <"Mintimate's Blog">"#;
        let escaped = yaml_escape_str(raw_author);
        assert_eq!(escaped, r#"Mintimate <\"Mintimate's Blog\">"#);

        // 拼接为 YAML 补丁
        let yaml_snippet = format!(
            "patch:\n  \"preset_color_schemes/mint_light_green/author\": \"{}\"\n",
            escaped
        );

        // 校验 YAML 合法性
        let val_res = validate_yaml(&yaml_snippet, "weasel.custom.yaml");
        assert!(val_res.is_ok(), "YAML 验证失败: {:?}", val_res.err());

        // 解析并验证反序列化出的内容恢复为原始字符串
        let parsed: serde_yaml::Value = serde_yaml::from_str(&yaml_snippet).unwrap();
        let author_val = parsed
            .get("patch")
            .and_then(|p| p.get("preset_color_schemes/mint_light_green/author"))
            .and_then(|v| v.as_str())
            .unwrap();
        assert_eq!(author_val, raw_author);
    }

    #[test]
    fn test_typing_stats_toggle() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_stats_toggle");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        // 模拟已存在方案文件
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n").unwrap();

        // 1. 开启打字统计
        let mut config = patcher::load_unified_config(u_str);
        config.rime_ice_toggles.enable_typing_stats = true;
        let save_res = patcher::save_unified_config(u_str, config);
        assert!(save_res.is_ok());

        // 检查 lua 文件是否存在
        let lua_file = temp_dir.join("lua").join("input_stats.lua");
        assert!(lua_file.exists());

        // 检查 rime_ice.custom.yaml 是否挂载了 filter
        let custom_content = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(custom_content.contains("lua_filter@*input_stats"));

        // 2. 关闭打字统计
        let mut config_disabled = patcher::load_unified_config(u_str);
        assert!(config_disabled.rime_ice_toggles.enable_typing_stats);
        config_disabled.rime_ice_toggles.enable_typing_stats = false;
        let save_dis_res = patcher::save_unified_config(u_str, config_disabled);
        assert!(save_dis_res.is_ok());

        let custom_disabled_content = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(!custom_disabled_content.contains("lua_filter@*input_stats"));

        // 3. 测试常规保存保护：当磁盘已开启打字统计时，如果传入的 config 未携带 enable_typing_stats，防意外冲刷
        let mut config_reopen = patcher::load_unified_config(u_str);
        config_reopen.rime_ice_toggles.enable_typing_stats = true;
        let _ = patcher::save_unified_config(u_str, config_reopen);
        assert!(patcher::load_unified_config(u_str).rime_ice_toggles.enable_typing_stats);

        let mut general_config = patcher::load_unified_config(u_str);
        general_config.rime_ice_toggles.enable_typing_stats = false; // 模拟前端旧状态
        let current_disk = patcher::load_unified_config(u_str);
        if current_disk.rime_ice_toggles.enable_typing_stats && !general_config.rime_ice_toggles.enable_typing_stats {
            general_config.rime_ice_toggles.enable_typing_stats = true;
        }
        let _ = patcher::save_unified_config(u_str, general_config);
        assert!(patcher::load_unified_config(u_str).rime_ice_toggles.enable_typing_stats, "常规保存时必须保持已开启的打字统计滤镜");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_wanxiang_and_grammar_switch_saving_issue_3() {
        use patcher::{clean_duplicate_yaml_keys, resolve_switch_index_for_schema};

        // 1. 测试 duplicate keys 平滑自愈
        let duplicate_yaml = "patch:\n  \"switches/@3/reset\": 0\n  \"switches/@3/reset\": 1\n";
        let cleaned = clean_duplicate_yaml_keys(duplicate_yaml);
        assert!(cleaned.contains("\"switches/@3/reset\": 1"));
        assert!(!cleaned.contains("\"switches/@3/reset\": 0"));

        // 2. 测试 wanxiang_lite 与 wanxiang 的开关索引精准区分 (Issue #3)
        let idx_lite_s2t = resolve_switch_index_for_schema("C:\\fake_dir", "wanxiang_lite", "traditionalization");
        let idx_wx_s2t = resolve_switch_index_for_schema("C:\\fake_dir", "wanxiang", "traditionalization");
        assert_eq!(idx_lite_s2t, Some(6), "wanxiang_lite 的繁简开关索引必须为 6");
        assert_eq!(idx_wx_s2t, Some(7), "wanxiang 全量版的繁简开关索引必须为 7");

        // 3. 测试白霜拼音、薄荷拼音、万象拼音保存 Octagram 语言模型与上下文建议参数
        let temp_dir = std::env::temp_dir().join("weaseltune_test_issue_3");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let _ = std::fs::create_dir_all(&temp_dir);
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(temp_dir.join("rime_frost.schema.yaml"), "schema:\n  schema_id: rime_frost\n").unwrap();
        std::fs::write(temp_dir.join("rime_frost_t9.schema.yaml"), "schema:\n  schema_id: rime_frost_t9\n").unwrap();
        std::fs::write(temp_dir.join("rime_mint.schema.yaml"), "schema:\n  schema_id: rime_mint\n").unwrap();
        std::fs::write(temp_dir.join("rime_mint_flypy.schema.yaml"), "schema:\n  schema_id: rime_mint_flypy\n").unwrap();
        std::fs::write(temp_dir.join("wanxiang.schema.yaml"), "schema:\n  schema_id: wanxiang\nswitches:\n  - name: ascii_mode\n  - name: char_priority\n  - name: charset_filter\n").unwrap();
        std::fs::write(temp_dir.join("wanxiang_t9.schema.yaml"), "schema:\n  schema_id: wanxiang_t9\n").unwrap();

        let mut config = patcher::load_unified_config(u_str);
        config.rime_ice_toggles.enable_grammar = true;
        config.rime_ice_toggles.grammar_model = "wanxiang-lts-zh-hans.gram".to_string();
        config.rime_ice_toggles.traditionalization = false;
        config.rime_ice_toggles.search_single_char = true;
        config.rime_ice_toggles.charset_filter = true;
        config.fuzzy_pinyin.z_zh = true;

        let save_res = patcher::save_unified_config(u_str, config);
        assert!(save_res.is_ok(), "保存配置失败: {:?}", save_res.err());

        // 验证白霜拼音补丁
        let frost_custom = std::fs::read_to_string(temp_dir.join("rime_frost.custom.yaml")).unwrap();
        assert!(frost_custom.contains("grammar/language"), "白霜拼音必须成功写入语言模型补丁");
        assert!(frost_custom.contains("\"grammar/collocation_penalty\": -14"), "白霜拼音必须包含搭配惩罚权重");
        assert!(frost_custom.contains("\"grammar/collocation_min_length\": 3"), "万象模型搭配最小长度必须自动对齐官方最佳实践 3");
        assert!(frost_custom.contains("\"grammar/collocation_max_length\": 6"), "万象模型搭配最大长度必须自动对齐官方最佳实践 6");
        assert!(frost_custom.contains("\"translator/contextual_suggestions\": false"), "万象/八股文模型下原生单字联想必须为 false");
        assert!(frost_custom.contains("\"translator/max_homophones\": 8"), "同音字深度必须为 8");
        assert!(frost_custom.contains("speller/algebra/+"), "全拼方案正常包含模糊音");

        // 验证白霜九键 (非全拼) 不含模糊音
        let frost_t9_custom = std::fs::read_to_string(temp_dir.join("rime_frost_t9.custom.yaml")).unwrap();
        assert!(!frost_t9_custom.contains("speller/algebra/+"), "九键方案严禁写入全拼模糊音");

        // 验证薄荷小鹤双拼 (非全拼) 不含模糊音
        let mint_flypy_custom = std::fs::read_to_string(temp_dir.join("rime_mint_flypy.custom.yaml")).unwrap();
        assert!(!mint_flypy_custom.contains("speller/algebra/+"), "薄荷双拼严禁写入全拼模糊音");

        // 验证万象拼音补丁及开关
        let wx_custom = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        assert!(wx_custom.contains("grammar/language"), "万象拼音必须成功写入语言模型补丁");
        assert!(wx_custom.contains("\"grammar/collocation_penalty\": -14"));
        assert!(wx_custom.contains("\"translator/contextual_suggestions\": false"));
        assert!(wx_custom.contains("\"translator/max_homophones\": 8"));
        assert!(wx_custom.contains("switches/@1/reset\": 1"), "万象单字优先开关必须生效");
        assert!(wx_custom.contains("switches/@2/reset\": 1"), "万象字符集过滤开关必须生效");

        // 验证万象九键 (非全拼) 不含模糊音
        let wx_t9_custom = std::fs::read_to_string(temp_dir.join("wanxiang_t9.custom.yaml")).unwrap();
        assert!(!wx_t9_custom.contains("speller/algebra/+"), "万象九键严禁写入全拼模糊音");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_rime_ice_double_pinyin_support() {
        assert!(patcher::is_rime_ice_double_pinyin("double_pinyin_flypy"));
        assert!(patcher::is_rime_ice_double_pinyin("double_pinyin_mspy"));
        assert!(patcher::is_rime_ice_double_pinyin("double_pinyin"));
        assert!(!patcher::is_rime_ice_double_pinyin("rime_ice"));
        assert!(!patcher::is_rime_ice_double_pinyin("pinyin_simp"));

        let temp_dir = std::env::temp_dir().join(format!("weaseltune_test_dp_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let flypy_schema = r#"
schema:
  schema_id: double_pinyin_flypy
  name: 小鹤双拼
switches:
  - name: ascii_mode
    states: [ 中, Ａ ]
  - name: ascii_punct
    states: [ ¥, $ ]
  - name: traditionalization
    states: [ 简, 繁 ]
  - name: emoji
    states: [ 💀, 😄 ]
  - name: full_shape
    states: [ 半角, 全角 ]
  - name: search_single_char
    states: [ 词, 单 ]
  - name: dict_comment
    states: [ 译关, 译开 ]
"#;
        std::fs::write(temp_dir.join("double_pinyin_flypy.schema.yaml"), flypy_schema).unwrap();

        let mut config = patcher::load_unified_config(u_str);
        config.schemas.push(patcher::SchemaItem {
            id: "double_pinyin_flypy".to_string(),
            name: "小鹤双拼".to_string(),
            enabled: true,
            description: "".to_string(),
            file_path: "".to_string(),
        });
        config.rime_ice_toggles.search_single_char = true;
        config.rime_ice_toggles.dict_comment_chinese_to_english = true;
        config.fuzzy_pinyin.z_zh = true;
        config.fuzzy_pinyin.c_ch = true;

        let save_res = patcher::save_unified_config(u_str, config);
        assert!(save_res.is_ok(), "保存配置失败: {:?}", save_res.err());

        let dp_custom = std::fs::read_to_string(temp_dir.join("double_pinyin_flypy.custom.yaml")).unwrap();
        // 验证 switches reset 正确生成
        assert!(dp_custom.contains("switches/@5/reset\": 1"), "search_single_char 开关应正确重置");
        // 验证 dict_comment_filter 正常生成
        assert!(dp_custom.contains("dict_comment_filter:"), "双拼方案必须包含中英释义滤镜");
        assert!(dp_custom.contains("enable_chinese_to_english: true"));
        // 验证模糊音被严禁写入双拼方案
        assert!(!dp_custom.contains("speller/algebra/+"), "全拼模糊音严禁污染双拼方案");
        assert!(!dp_custom.contains("derive/^([zcs])h/$1/"), "平翘舌规则严禁写入双拼");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_app_options_inline_inheritance_and_empty_switcher_hotkeys() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_app_hotkeys_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 模拟旧配置：只设置了 ascii_mode: true，未显式设置 inline_preedit，同时 style/inline_preedit 为 true
        let initial_weasel_custom = r#"patch:
  "style/inline_preedit": true
  "app_options/Antigravity IDE.exe/ascii_mode": true
  "app_options/legacy_box.exe/ascii_mode": true
  "app_options/legacy_box.exe/inline_preedit": false
"#;
        std::fs::write(temp_dir.join("weasel.custom.yaml"), initial_weasel_custom).unwrap();

        let mut config = patcher::load_unified_config(u_str);
        // 1. 验证未写 inline_preedit 的应用继承全局 style.inline_preedit = true
        let antigravity = config
            .app_options
            .iter()
            .find(|a| a.app_name == "Antigravity IDE.exe")
            .expect("应保留 Antigravity IDE.exe");
        assert!(antigravity.ascii_mode);
        assert!(
            antigravity.inline_preedit,
            "未单独配置 inline_preedit 时必须继承全局 true，不可误设为 false"
        );

        let legacy_box = config
            .app_options
            .iter()
            .find(|a| a.app_name == "legacy_box.exe")
            .expect("应保留 legacy_box.exe");
        assert!(!legacy_box.inline_preedit, "显式配置的 false 必须保持 false");

        // 2. 添加一个Keep Chinese + inline_preedit=true 的规则，并清空方案切换快捷键
        config.app_options.push(patcher::AppOptionItem {
            app_name: "WeChat.exe".to_string(),
            ascii_mode: false,
            inline_preedit: true,
        });
        config.key_bindings.switcher_hotkeys = vec![];

        let save_res = patcher::save_unified_config(u_str, config);
        assert!(save_res.is_ok(), "保存失败: {:?}", save_res.err());

        // 验证 weasel.custom.yaml：Antigravity IDE.exe 和 WeChat.exe 都不会被注入 inline_preedit: false
        let saved_weasel = std::fs::read_to_string(temp_dir.join("weasel.custom.yaml")).unwrap();
        assert!(!saved_weasel.contains(r#""app_options/Antigravity IDE.exe/inline_preedit": false"#));
        assert!(!saved_weasel.contains(r#""app_options/WeChat.exe/inline_preedit": false"#));
        assert!(saved_weasel.contains(r#""app_options/WeChat.exe/ascii_mode": false"#));
        assert!(saved_weasel.contains(r#""app_options/legacy_box.exe/inline_preedit": false"#));

        // 验证 default.custom.yaml 显式写入了空快捷键数组
        let saved_default = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(
            saved_default.contains(r#""switcher/hotkeys": []"#),
            "空快捷键列表必须显式写入 [] 以覆盖 default.yaml，实际内容:\n{}",
            saved_default
        );

        // 3. 重新载入，验证 WeChat.exe 未丢失、inline_preedit 仍为 true、switcher_hotkeys 仍为空数组
        let reloaded = patcher::load_unified_config(u_str);
        assert!(
            reloaded.key_bindings.switcher_hotkeys.is_empty(),
            "重新载入时为空的 switcher_hotkeys 不可被回退为默认按键"
        );
        let wechat = reloaded
            .app_options
            .iter()
            .find(|a| a.app_name == "WeChat.exe")
            .expect("ascii_mode=false 的规则也不应丢失");
        assert!(!wechat.ascii_mode);
        assert!(wechat.inline_preedit);

        // 4. 探测系统应用不崩溃
        let apps = detector::detect_system_applications();
        assert!(!apps.is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_candidate_sorting_and_pin_cand_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_sorting_pin_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let default_yaml = r#"schema_list:
  - schema: rime_ice
  - schema: double_pinyin_flypy
"#;
        std::fs::write(temp_dir.join("default.custom.yaml"), format!("patch:\n  schema_list:\n    - schema: rime_ice\n    - schema: double_pinyin_flypy\n")).unwrap();
        let _ = default_yaml;

        let ice_schema = r#"schema:
  schema_id: rime_ice
  name: 雾凇拼音
pin_cand_filter:
  - "d\t的"
  - "m\t吗 嘛"
  - "hm\t后面"
long_word_filter:
  count: 2
  idx: 4
reduce_english_filter:
  mode: custom
  idx: 2
"#;
        let flypy_schema = r#"schema:
  schema_id: double_pinyin_flypy
  name: 小鹤双拼
pin_cand_filter:
  - "d\t的"
reduce_english_filter:
  mode: custom
  idx: 2
"#;
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), ice_schema).unwrap();
        std::fs::write(temp_dir.join("double_pinyin_flypy.schema.yaml"), flypy_schema).unwrap();

        // 1. 测试从 schema.yaml 读取默认置顶与排序参数
        let ice_state = patcher::get_schema_toggles_and_fuzzy(u_str, "rime_ice");
        assert!(ice_state.toggles.enable_user_dict);
        assert!(ice_state.toggles.enable_long_word_filter);
        assert_eq!(ice_state.toggles.reduce_english_mode, "custom");
        assert_eq!(
            ice_state.toggles.pin_cand_rules,
            vec![
                patcher::PinCandRule { code: "d".to_string(), candidates: "的".to_string() },
                patcher::PinCandRule { code: "m".to_string(), candidates: "吗 嘛".to_string() },
                patcher::PinCandRule { code: "hm".to_string(), candidates: "后面".to_string() },
            ]
        );

        // 2. 修改并保存：关闭自动调频、关闭长词优先、英文降权改为 all、自定义置顶规则
        let mut config = patcher::load_unified_config(u_str);
        config.rime_ice_toggles.enable_user_dict = false;
        config.rime_ice_toggles.enable_long_word_filter = false;
        config.rime_ice_toggles.reduce_english_mode = "all".to_string();
        config.rime_ice_toggles.pin_cand_rules = vec![
            patcher::PinCandRule { code: "hm".to_string(), candidates: "号码 后面".to_string() },
            patcher::PinCandRule { code: "ni hao".to_string(), candidates: "你好 > 拟好".to_string() },
        ];
        patcher::save_unified_config(u_str, config).unwrap();

        let ice_custom = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(ice_custom.contains(r#""translator/enable_user_dict": false"#));
        assert!(ice_custom.contains(r#""long_word_filter/idx": 9999"#));
        assert!(ice_custom.contains(r#""reduce_english_filter/mode": all"#));
        assert!(ice_custom.contains(r#""hm\t号码 后面""#));
        assert!(ice_custom.contains(r#""ni hao\t你好 > 拟好""#));

        // 双拼不挂载 long_word_filter
        let flypy_custom = std::fs::read_to_string(temp_dir.join("double_pinyin_flypy.custom.yaml")).unwrap();
        assert!(flypy_custom.contains(r#""translator/enable_user_dict": false"#));
        assert!(!flypy_custom.contains("long_word_filter"));

        // 3. 验证往返重载准确还原
        let reloaded = patcher::load_unified_config(u_str);
        assert!(!reloaded.rime_ice_toggles.enable_user_dict);
        assert!(!reloaded.rime_ice_toggles.enable_long_word_filter);
        assert_eq!(reloaded.rime_ice_toggles.reduce_english_mode, "all");
        assert_eq!(reloaded.rime_ice_toggles.pin_cand_rules.len(), 2);
        assert_eq!(reloaded.rime_ice_toggles.pin_cand_rules[0].code, "hm");
        assert_eq!(reloaded.rime_ice_toggles.pin_cand_rules[0].candidates, "号码 后面");

        // 4. 清空 pin_cand_rules 并设为 none，确保不会回退继承 schema.yaml 默认置顶
        let mut cleared = reloaded;
        cleared.rime_ice_toggles.reduce_english_mode = "none".to_string();
        cleared.rime_ice_toggles.pin_cand_rules = vec![];
        patcher::save_unified_config(u_str, cleared).unwrap();

        let ice_cleared_yaml = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(ice_cleared_yaml.contains(r#""pin_cand_filter": []"#));
        assert!(ice_cleared_yaml.contains(r#""reduce_english_filter/mode": none"#));

        let reloaded_cleared = patcher::load_unified_config(u_str);
        assert_eq!(reloaded_cleared.rime_ice_toggles.reduce_english_mode, "none");
        assert!(
            reloaded_cleared.rime_ice_toggles.pin_cand_rules.is_empty(),
            "显式清空 pin_cand_filter 后绝不可回退继承 schema.yaml 默认值"
        );
        let reloaded_ice_state = patcher::get_schema_toggles_and_fuzzy(u_str, "rime_ice");
        assert!(reloaded_ice_state.toggles.pin_cand_rules.is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_schema_store_catalog_zip_extraction_and_manifest() {
        use std::io::Write;

        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_schema_store_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 1. 预置用户自定义文件，验证解压绝不覆盖
        std::fs::write(temp_dir.join("default.custom.yaml"), "patch:\n  # user custom\n").unwrap();
        std::fs::write(temp_dir.join("custom_phrase.txt"), "我的短语\twddy\t100\n").unwrap();

        // 2. 构造一个模拟 GitHub 仓库归档的 zip（带顶层包裹目录 + 恶意路径 + 用户文件 + 正常方案文件）
        let zip_path = temp_dir.join("sample_archive.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();

            zw.start_file("rime-ice-main/rime_ice.schema.yaml", opts).unwrap();
            zw.write_all(b"schema:\n  schema_id: rime_ice\nengine:\n  filters:\n    - lua_filter@*dict_comment_filter\n").unwrap();

            zw.start_file("rime-ice-main/lua/dict_comment_filter.lua", opts).unwrap();
            zw.write_all(b"-- dict comment lua\n").unwrap();

            zw.start_file("rime-ice-main/default.custom.yaml", opts).unwrap();
            zw.write_all(b"SHOULD_NOT_OVERWRITE\n").unwrap();

            zw.start_file("rime-ice-main/custom_phrase.txt", opts).unwrap();
            zw.write_all(b"SHOULD_NOT_OVERWRITE_PHRASES\n").unwrap();

            zw.start_file("rime-ice-main/.github/workflows/ci.yml", opts).unwrap();
            zw.write_all(b"name: ci\n").unwrap();

            zw.start_file("../escape.txt", opts).unwrap();
            zw.write_all(b"evil").unwrap();

            zw.finish().unwrap();
        }

        let (extracted_files, skipped) = schema_store::extract_zip_safely(&zip_path, &temp_dir).unwrap();
        assert_eq!(extracted_files.len(), 2, "只应解压 rime_ice.schema.yaml 与 lua/dict_comment_filter.lua");
        assert_eq!(skipped, 2, "应跳过并保护已存在的 default.custom.yaml 与 custom_phrase.txt");
        assert!(extracted_files.contains(&"rime_ice.schema.yaml".to_string()));
        assert!(extracted_files.contains(&"lua/dict_comment_filter.lua".to_string()));

        assert!(temp_dir.join("rime_ice.schema.yaml").exists());
        assert!(temp_dir.join("lua/dict_comment_filter.lua").exists());
        assert!(!temp_dir.join(".github").exists());
        assert!(!temp_dir.join("rime-ice-main").exists(), "应自动剥离 GitHub 归档单层包裹目录");

        assert_eq!(
            std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap(),
            "patch:\n  # user custom\n"
        );
        assert_eq!(
            std::fs::read_to_string(temp_dir.join("custom_phrase.txt")).unwrap(),
            "我的短语\twddy\t100\n"
        );

        // 3. 验证目录探测、清单读写与更新比较逻辑
        std::fs::write(temp_dir.join("wanxiang-lts-zh-hans.gram"), b"gram").unwrap();

        // 测试 gzip 解压（模拟 Qwen3-14B 模型与校准词库）
        let gz_src = temp_dir.join("qwen14b-zh-hans.gram.gz");
        {
            use flate2::write::GzEncoder;
            use flate2::Compression;
            let f = std::fs::File::create(&gz_src).unwrap();
            let mut enc = GzEncoder::new(f, Compression::default());
            enc.write_all(b"QWEN14B_GRAM_PAYLOAD").unwrap();
            enc.finish().unwrap();
        }
        schema_store::decompress_gzip_file(&gz_src, &temp_dir.join("qwen14b-zh-hans.gram")).unwrap();
        assert_eq!(
            std::fs::read(temp_dir.join("qwen14b-zh-hans.gram")).unwrap(),
            b"QWEN14B_GRAM_PAYLOAD"
        );
        std::fs::create_dir_all(temp_dir.join("custom_dicts")).unwrap();
        std::fs::write(temp_dir.join("custom_dicts/cs_ai.dict.yaml"), "name: cs_ai\n").unwrap();
        std::fs::write(temp_dir.join("custom_dicts/idiom.dict.yaml"), "name: idiom\n").unwrap();

        let catalog = schema_store::get_catalog_with_local_state(u_str);
        assert_eq!(catalog.len(), 10, "应包含 5 个开源方案 + 2 个语法模型 + 2 个扩展词库包 + 1 个可选 Lua 插件");

        let wx = catalog.iter().find(|i| i.id == "wanxiang").unwrap();
        assert_eq!(wx.variants.len(), 12, "万象应包含 Base/Lite/Pure + 9 种 Pro 辅助码变体");

        let qwen_gram = catalog.iter().find(|i| i.id == "qwen14b_grammar").unwrap();
        assert!(qwen_gram.detected_locally);
        let qwen_dicts = catalog.iter().find(|i| i.id == "qwen14b_dicts").unwrap();
        assert_eq!(qwen_dicts.variants.len(), 6);
        assert!(qwen_dicts.detected_locally);
        assert_eq!(qwen_dicts.installed_variants, vec!["cs_ai".to_string()]);
        let frost_cells = catalog.iter().find(|i| i.id == "frost_cell_dicts").unwrap();
        assert_eq!(frost_cells.variants.len(), 23);
        assert!(frost_cells.detected_locally);
        assert_eq!(frost_cells.installed_variants, vec!["idiom".to_string()]);

        let harry = catalog.iter().find(|i| i.id == "rime_ice_harry").unwrap();
        assert!(harry.detected_locally);
        let official = catalog.iter().find(|i| i.id == "rime_ice_official").unwrap();
        assert!(!official.detected_locally, "检测到 Harry 版特征时，不应同时把官方原版误判为已安装");
        let gram = catalog.iter().find(|i| i.id == "wanxiang_grammar").unwrap();
        assert!(gram.detected_locally);

        // 切换为官方原版 rime_ice.schema.yaml（不含 dict_comment_filter / markdown）后应互斥识别为官方原版
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n").unwrap();
        let catalog_official = schema_store::get_catalog_with_local_state(u_str);
        assert!(!catalog_official.iter().find(|i| i.id == "rime_ice_harry").unwrap().detected_locally);
        assert!(catalog_official.iter().find(|i| i.id == "rime_ice_official").unwrap().detected_locally);

        // 4. 镜像 URL 拼接与更新判断
        assert_eq!(
            schema_store::apply_mirror_url("https://github.com/a/b.zip", Some("https://ghfast.top")),
            "https://ghfast.top/https://github.com/a/b.zip"
        );
        assert_eq!(
            schema_store::apply_mirror_url("https://github.com/a/b.zip", None),
            "https://github.com/a/b.zip"
        );
        assert!(schema_store::compute_has_update(Some("v18.2.0"), Some("2026-11-01"), "v18.2.1", "2026-11-23"));
        assert!(!schema_store::compute_has_update(Some("v18.2.1"), Some("2026-11-23"), "v18.2.1", "2026-11-23"));

        // 5. 测试卸载与用户配置保护（只删清单追踪文件、清理空目录、绝不删 custom.yaml 与 custom_phrase.txt）
        let mut manifest = schema_store::InstalledSchemaManifest::default();
        manifest.records.insert(
            "rime_ice_harry".to_string(),
            schema_store::InstalledSchemaRecord {
                id: "rime_ice_harry".to_string(),
                variant: "main".to_string(),
                version: "abc1234".to_string(),
                updated_at: "2026-12-06".to_string(),
                installed_at: "2026-12-06".to_string(),
                source_url: "https://example.com/a.zip".to_string(),
                files: vec![
                    "rime_ice.schema.yaml".to_string(),
                    "lua/dict_comment_filter.lua".to_string(),
                    "default.custom.yaml".to_string(), // 即使清单误包含，也必须被保护
                ],
                variant_versions: std::collections::HashMap::new(),
            },
        );
        let removed = schema_store::uninstall_item_files_internal(u_str, "rime_ice_harry", &mut manifest);
        assert_eq!(removed, 2, "应只删除 2 个方案文件，保护 default.custom.yaml");
        assert!(!temp_dir.join("rime_ice.schema.yaml").exists());
        assert!(!temp_dir.join("lua/dict_comment_filter.lua").exists());
        assert!(!temp_dir.join("lua").exists(), "空子目录 lua/ 应被自动清理");
        assert!(temp_dir.join("default.custom.yaml").exists(), "用户 custom.yaml 绝不可被卸载删除");
        assert!(temp_dir.join("custom_phrase.txt").exists(), "用户 custom_phrase.txt 绝不可被卸载删除");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_wanxiang_custom_dict_tone_conversion_and_packs() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_wx_tone_conv");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("dicts")).unwrap();
        std::fs::create_dir_all(temp_dir.join("custom_dicts")).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 1. 构造精简万象单字表（包含多音字与 Pro 辅助码 `;xx`）
        let zi_dict = "\
---
name: zi
version: \"1.0\"
sort: by_weight
...
不\tbù;iy\t90000
约\tyuē;ss\t50000
而\tér;er\t80000
同\ttóng;tk\t70000
银\tyín;jn\t60000
行\txíng;cr\t85000
行\tháng;cr\t45000
走\tzǒu;tu\t60000
绿\tlǜ;ss\t40000
色\tsè;db\t50000
略\tlüè;tn\t35000
过\tguò;cz\t75000
模\tmó;mu\t42000
型\txíng;kj\t41000
";
        std::fs::write(temp_dir.join("dicts/zi.dict.yaml"), zi_dict).unwrap();
        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\n",
        )
        .unwrap();

        // 同时写入万象自带的 custom_phrase.dict.yaml，确认不会被误扫为外挂词库
        std::fs::write(
            temp_dir.join("custom_phrase.dict.yaml"),
            "---\nname: custom_phrase\n...\n吧\tb\t5\n",
        )
        .unwrap();

        // 2. 构造无声调自定义词库（含成语、多音字、ü/lue、中英混排/纯英文过滤、已带调、无拼音列）
        let raw_custom = "\
---
name: idiom
version: \"1.0\"
sort: by_weight
...
不约而同\tbu yue er tong\t978
银行\tyin hang\t500
行走\txing zou\t500
绿色\tlv se\t300
略过\tlue guo\t200
DeepSeek\tdeepseek\t98
GPT模型\tgpt mo xing\t100
阿爸\tā bà\t716
不约
";
        let src_dict = temp_dir.join("custom_dicts/idiom.dict.yaml");
        std::fs::write(&src_dict, raw_custom).unwrap();

        // 验证辅助函数
        assert_eq!(patcher::strip_pinyin_tones("lüè"), "lve");
        assert_eq!(patcher::strip_pinyin_tones("bù"), "bu");
        assert!(patcher::has_pinyin_tone_mark("bù yuē"));
        assert!(!patcher::has_pinyin_tone_mark("bu yue"));

        // 3. 保存统一配置并启用该外挂词库（custom_phrase.dict.yaml 必须被排除）
        let mut cfg = patcher::load_unified_config(u_str);
        assert_eq!(cfg.custom_dicts.len(), 1, "custom_phrase.dict.yaml 不应被误扫为外挂词库");
        assert!(!cfg.custom_dicts[0].enabled);
        cfg.custom_dicts[0].enabled = true;
        patcher::save_unified_config(u_str, cfg).unwrap();

        // 4. 校验根目录扁平生成的万象带调词库内容
        let wx_dict_path = temp_dir.join("wx_pack_idiom.dict.yaml");
        assert!(wx_dict_path.exists(), "应在根目录生成扁平词典 wx_pack_idiom.dict.yaml");
        let converted = std::fs::read_to_string(&wx_dict_path).unwrap();
        assert!(converted.contains("name: wx_pack_idiom"));
        assert!(converted.contains("不约而同\tbù yuē ér tóng\t978"));
        assert!(converted.contains("银行\tyín háng\t500"));
        assert!(converted.contains("行走\txíng zǒu\t500"));
        assert!(converted.contains("绿色\tlǜ sè\t300"));
        assert!(converted.contains("略过\tlüè guò\t200"));
        assert!(!converted.contains("DeepSeek\tdeepseek"), "纯英文非拼音词条应被过滤避免 Rime 报错");
        assert!(!converted.contains("GPT模型\tgpt"), "含非法拼音音节 gpt 的词条应被过滤");
        assert!(converted.contains("阿爸\tā bà\t716"));
        assert!(converted.contains("不约\tbù yuē"));

        // 原版无调词库必须保持原样
        assert_eq!(std::fs::read_to_string(&src_dict).unwrap(), raw_custom);

        // 5. 校验 wanxiang.custom.yaml 中的 translator/packs 挂载与注释保留
        let wx_custom = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        assert!(wx_custom.contains("\"translator/packs\":"));
        assert!(wx_custom.contains("- wx_pack_idiom"));
        assert!(wx_custom.contains("\"translator/spelling_hints\": 30"), "万象必须保持 spelling_hints=30 供 Lua 注释接管");
        assert!(wx_custom.contains("\"translator/always_show_comments\": true"), "万象必须保持 always_show_comments=true");

        // 6. 校验重新扫描能够从 wanxiang.custom.yaml 正确读回 enabled=true，且不会重复列出 wx_pack_*.dict.yaml
        let rescanned = patcher::scan_custom_dicts(u_str);
        assert_eq!(rescanned.len(), 1);
        assert!(rescanned[0].enabled);

        // 7. 取消勾选后重新保存，应清空 translator/packs 并读回 enabled=false
        let mut cfg2 = patcher::load_unified_config(u_str);
        cfg2.custom_dicts[0].enabled = false;
        patcher::save_unified_config(u_str, cfg2).unwrap();
        let wx_custom2 = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        assert!(wx_custom2.contains("\"translator/packs\": []"));
        let rescanned2 = patcher::scan_custom_dicts(u_str);
        assert!(!rescanned2[0].enabled);

        // 8. 删除自定义词库时同步清理根目录 wx_pack_ 缓存
        patcher::delete_custom_dict_file(u_str, "idiom.dict.yaml").unwrap();
        assert!(!src_dict.exists());
        assert!(!wx_dict_path.exists());

        // 9. 验证卸载万象时清理 wx_pack_*.dict.yaml 与 build/wanxiang* / build/wx_pack_*，且不误删 userdb 与 .gram
        std::fs::write(temp_dir.join("wx_pack_leftover.dict.yaml"), "name: wx_pack_leftover\n").unwrap();
        std::fs::create_dir_all(temp_dir.join("build")).unwrap();
        std::fs::write(temp_dir.join("build/wanxiang.table.bin"), "bin").unwrap();
        std::fs::write(temp_dir.join("build/wx_pack_leftover.table.bin"), "bin").unwrap();
        std::fs::write(temp_dir.join("wanxiang-lts-zh-hans.gram"), "gram").unwrap();
        std::fs::create_dir_all(temp_dir.join("wanxiang.userdb")).unwrap();
        let mut wx_manifest = schema_store::InstalledSchemaManifest::default();
        schema_store::uninstall_item_files_internal(u_str, "wanxiang", &mut wx_manifest);
        assert!(!temp_dir.join("wx_pack_leftover.dict.yaml").exists());
        assert!(!temp_dir.join("build/wanxiang.table.bin").exists());
        assert!(!temp_dir.join("build/wx_pack_leftover.table.bin").exists());
        assert!(temp_dir.join("wanxiang-lts-zh-hans.gram").exists(), "独立语法模型必须保留");
        assert!(temp_dir.join("wanxiang.userdb").exists(), "用户词频库必须保留");

        // 10. 若 wanxiang.schema.yaml 不存在但残留 wanxiang.custom.yaml，保存配置不得重写残留补丁
        let _ = std::fs::remove_file(temp_dir.join("wanxiang.schema.yaml"));
        let _ = std::fs::remove_file(temp_dir.join("wanxiang.custom.yaml"));
        std::fs::write(temp_dir.join("wanxiang.custom.yaml"), "# orphan\n").unwrap();
        let cfg3 = patcher::load_unified_config(u_str);
        patcher::save_unified_config(u_str, cfg3).unwrap();
        assert_eq!(std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap(), "# orphan\n");

        // 11. 验证万象 custom_phrase.txt 自动同步为 custom_phrase.dict.yaml 与薄荷 @before 0 无键冲突
        std::fs::write(temp_dir.join("wanxiang.schema.yaml"), "schema:\n  schema_id: wanxiang\n").unwrap();
        std::fs::write(temp_dir.join("rime_mint.schema.yaml"), "schema:\n  schema_id: rime_mint\n").unwrap();
        let sample_phrases = vec![phrases::CustomPhraseItem {
            id: "1".to_string(),
            text: "FoliaMD".to_string(),
            code: "folia".to_string(),
            weight: Some(10),
        }];
        phrases::save_custom_phrases(u_str, sample_phrases, Some("custom_phrase.txt"), Some("wanxiang")).unwrap();
        let cp_dict = std::fs::read_to_string(temp_dir.join("custom_phrase.dict.yaml")).unwrap();
        assert!(cp_dict.contains("name: custom_phrase"));
        assert!(cp_dict.contains("FoliaMD\tfolia\t10"));

        let lua_code = "local M = {}\nfunction M.func(input, seg) local c = Candidate('', seg.start, seg._end, 'ok', '') c.quality = 99999 yield(c) end\nreturn M\n";
        let _ = patcher::save_custom_lua_script(u_str, "jt_zt_date", lua_code, "translator", true, "").unwrap();
        let cfg4 = patcher::load_unified_config(u_str);
        patcher::save_unified_config(u_str, cfg4).unwrap();
        let mint_custom = std::fs::read_to_string(temp_dir.join("rime_mint.custom.yaml")).unwrap();
        patcher::validate_yaml(&mint_custom, "rime_mint.custom.yaml").unwrap();
        assert!(mint_custom.contains("\"engine/translators/@before 0\": table_translator@custom_phrase"));
        assert!(mint_custom.contains("\"engine/translators/@before 1\": lua_translator@*custom.jt_zt_date"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_app_self_updater_helpers() {
        let sha_txt = "\u{feff}ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789  WeaselTune.exe\r\n\
                       1111111111111111111111111111111111111111111111111111111111111111  WeaselTune-windows-x64-portable.zip\r\n";
        assert_eq!(
            updater::parse_sha256_for_file(sha_txt, "WeaselTune.exe"),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".to_string())
        );
        assert_eq!(updater::parse_sha256_for_file(sha_txt, "not_exist.exe"), None);

        let err_403 = updater::classify_github_update_error(403);
        assert!(err_403.contains("限流") && err_403.contains("403"));
        let err_429 = updater::classify_github_update_error(429);
        assert!(err_429.contains("限流") && err_429.contains("429"));
        let err_502 = updater::classify_github_update_error(502);
        assert!(err_502.contains("502") && !err_502.contains("限流"));

        let script = updater::build_windows_self_replace_script(
            4242,
            std::path::Path::new("C:\\Harry's Tools\\WeaselTune.exe"),
            std::path::Path::new("C:\\Harry's Tools\\WeaselTune.exe.new"),
            std::path::Path::new("C:\\Harry's Tools\\WeaselTune.exe.old"),
        );
        assert!(script.contains("$targetPid = 4242"));
        assert!(script.contains("C:\\Harry''s Tools\\WeaselTune.exe"));
        assert!(script.contains("Wait-Process -Id $targetPid"));
        assert!(script.contains("Move-Item -LiteralPath $new -Destination $cur -Force"));
        assert!(script.contains("Start-Process -FilePath $cur"));
    }

    #[test]
    fn test_custom_punct_lua_and_grammar_defaults_issue_5() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_issue_5");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("rime_frost.schema.yaml"),
            "schema:\n  schema_id: rime_frost\n  name: 白霜拼音\n",
        )
        .unwrap();

        // 1. 语法模型推荐长度默认值
        assert_eq!(patcher::recommended_grammar_lens("wanxiang-lts-zh-hans", true), (6, 2));
        assert_eq!(patcher::recommended_grammar_lens("wanxiang-lts-zh-hans", false), (6, 3));
        assert_eq!(patcher::recommended_grammar_lens("qwen14b-zh-hans", true), (5, 2));
        assert_eq!(patcher::recommended_grammar_lens("qwen14b-zh-hans", false), (5, 2));

        // 2. 创建并保存自定义 Lua 脚本（jt/zt 日期） + 语法校验
        assert!(patcher::sanitize_lua_script_name("../bad").is_err());
        assert!(!patcher::validate_lua_script("hello world", "translator").valid);
        assert!(!patcher::validate_lua_script("local function f()\n  if true then\n    return 1\n", "translator").valid);
        assert!(!patcher::validate_lua_script("local x = 'unclosed\nreturn x", "translator").valid);
        assert!(!patcher::validate_lua_script("return 123", "translator").valid);
        let warn_check = patcher::validate_lua_script("local function f(input, seg) yield(Candidate('d', seg.start, seg._end, 'ok', '')) end\nreturn f\n", "translator");
        assert!(warn_check.valid);
        assert!(!warn_check.warnings.is_empty(), "缺少 cand.quality 应给出权重提示");
        assert!(patcher::save_custom_lua_script(u_str, "bad_lua", "not valid lua {", "translator", true, "").is_err());

        let lua_code = "-- jt/zt date\nlocal M = {}\nfunction M.func(input, seg)\n  local c = Candidate('date', seg.start, seg._end, '2026-12-22', ' 今天')\n  c.quality = 100\n  yield(c)\nend\nreturn M\n";
        let saved_lua = patcher::save_custom_lua_script(
            u_str,
            "jt_zt_date",
            lua_code,
            "translator",
            true,
            "快捷日期 jt/zt",
        )
        .unwrap();
        assert_eq!(saved_lua.file_name, "jt_zt_date.lua");
        assert!(temp_dir.join("lua/custom/jt_zt_date.lua").exists());
        assert_eq!(
            patcher::read_custom_lua_script(u_str, "jt_zt_date.lua").unwrap(),
            lua_code
        );

        // 3. 保存自定义标点 (+ / = 互换、多候选、跳过 `/`) + 自定义 Lua
        let mut cfg = patcher::load_unified_config(u_str);
        assert_eq!(cfg.custom_lua_scripts.len(), 1);
        assert!(cfg.custom_lua_scripts[0].enabled);

        cfg.custom_punct_rules = vec![
            patcher::CustomPunctRule {
                key: "=".to_string(),
                half_shape: "+".to_string(),
                full_shape: String::new(),
                enabled: true,
            },
            patcher::CustomPunctRule {
                key: "+".to_string(),
                half_shape: "=".to_string(),
                full_shape: String::new(),
                enabled: true,
            },
            patcher::CustomPunctRule {
                key: "|".to_string(),
                half_shape: "·|｜".to_string(),
                full_shape: String::new(),
                enabled: true,
            },
            patcher::CustomPunctRule {
                key: "/".to_string(),
                half_shape: "、".to_string(),
                full_shape: String::new(),
                enabled: true,
            },
        ];
        patcher::save_unified_config(u_str, cfg).unwrap();

        let default_custom = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(default_custom.contains("\"punctuator/half_shape/+\":"));
        assert!(default_custom.contains("    \"=\": \"+\""));
        assert!(default_custom.contains("    \"+\": \"=\""));
        assert!(default_custom.contains("    \"|\": [\"·\", \"｜\"]"));
        assert!(default_custom.contains("    \"/\": \"、\""));
        // 校验生成的 YAML 完全合法
        patcher::validate_yaml(&default_custom, "default.custom.yaml").unwrap();

        let frost_custom = std::fs::read_to_string(temp_dir.join("rime_frost.custom.yaml")).unwrap();
        assert!(frost_custom.contains("\"punctuator/half_shape/+\":"));
        assert!(frost_custom.contains("    \"=\": \"+\""));
        assert!(frost_custom.contains("\"engine/translators/@before 0\": lua_translator@*custom.jt_zt_date"));
        patcher::validate_yaml(&frost_custom, "rime_frost.custom.yaml").unwrap();

        // 4. 重新加载后保留全部自定义标点与 Lua 状态（哪怕重新改皮肤部署也不会丢失）
        let reloaded = patcher::load_unified_config(u_str);
        assert_eq!(reloaded.custom_punct_rules.len(), 4);
        assert_eq!(reloaded.custom_lua_scripts.len(), 1);
        assert!(reloaded.custom_lua_scripts[0].enabled);

        // 4.5 验证备份快照会完整备份并恢复 weaseltune_custom_patches.json 与 lua/custom/*.lua
        let snap_id = backup::create_snapshot(u_str, Some("test_custom")).unwrap();
        let snaps = backup::list_snapshots(u_str);
        let snap = snaps.iter().find(|s| s.id == snap_id).unwrap();
        assert!(snap.files.contains(&"weaseltune_custom_patches.json".to_string()));
        assert!(snap.files.contains(&"lua/custom/jt_zt_date.lua".to_string()));
        let _ = std::fs::remove_file(temp_dir.join("lua/custom/jt_zt_date.lua"));
        let _ = std::fs::remove_file(temp_dir.join("weaseltune_custom_patches.json"));
        backup::restore_snapshot(u_str, &snap_id).unwrap();
        assert!(temp_dir.join("lua/custom/jt_zt_date.lua").exists());
        assert!(temp_dir.join("weaseltune_custom_patches.json").exists());

        // 5. 删除 Lua 脚本同步移除文件与元数据
        patcher::delete_custom_lua_script(u_str, "jt_zt_date.lua").unwrap();
        assert!(!temp_dir.join("lua/custom/jt_zt_date.lua").exists());
        assert!(patcher::scan_custom_lua_scripts(u_str).is_empty());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_migration_bundle_export_import() {
        let src_dir = std::env::temp_dir().join("weaseltune_test_bundle_src");
        let dst_dir = std::env::temp_dir().join("weaseltune_test_bundle_dst");
        let zip_path = std::env::temp_dir().join("weaseltune_test_bundle.zip");
        let _ = std::fs::remove_dir_all(&src_dir);
        let _ = std::fs::remove_dir_all(&dst_dir);
        let _ = std::fs::remove_file(&zip_path);

        // 构造源目录的 1~5 项文件 + 应被排除的其他文件
        std::fs::create_dir_all(src_dir.join("custom_dicts/wanxiang")).unwrap();
        std::fs::create_dir_all(src_dir.join("lua/custom")).unwrap();
        std::fs::write(src_dir.join("weasel.custom.yaml"), "patch:\n  style/horizontal: true\n").unwrap();
        std::fs::write(src_dir.join("default.custom.yaml"), "patch:\n  menu/page_size: 5\n").unwrap();
        std::fs::write(src_dir.join("custom_phrase.txt"), "测试\tcs\t1\n").unwrap();
        std::fs::write(src_dir.join("custom_dicts/my_words.dict.yaml"), "name: my_words\n").unwrap();
        std::fs::write(src_dir.join("custom_dicts/wanxiang/legacy.dict.yaml"), "ignored\n").unwrap();
        std::fs::write(src_dir.join("lua/custom/jt_zt.lua"), "return function() end\n").unwrap();
        std::fs::write(src_dir.join("weaseltune_custom_patches.json"), "{}").unwrap();
        std::fs::write(src_dir.join("typing_stats.jsonl"), "stats\n").unwrap();

        // 路径白名单与防穿越校验
        assert!(backup::is_allowed_migration_relpath("weasel.custom.yaml"));
        assert!(backup::is_allowed_migration_relpath("custom_phrase_flypy.txt"));
        assert!(backup::is_allowed_migration_relpath("custom_dicts/my_words.dict.yaml"));
        assert!(backup::is_allowed_migration_relpath("lua/custom/jt_zt.lua"));
        assert!(backup::is_allowed_migration_relpath("weaseltune_custom_patches.json"));
        assert!(!backup::is_allowed_migration_relpath("custom_dicts/wanxiang/legacy.dict.yaml"));
        assert!(!backup::is_allowed_migration_relpath("typing_stats.jsonl"));
        assert!(!backup::is_allowed_migration_relpath("../evil.custom.yaml"));

        // 导出
        let exp = backup::export_migration_bundle(src_dir.to_str().unwrap(), &zip_path).unwrap();
        assert_eq!(exp.file_count, 6);

        // 导入至全新目录
        let imp = backup::import_migration_bundle(dst_dir.to_str().unwrap(), &zip_path).unwrap();
        assert_eq!(imp.file_count, 6);
        assert!(dst_dir.join("weasel.custom.yaml").exists());
        assert!(dst_dir.join("default.custom.yaml").exists());
        assert!(dst_dir.join("custom_phrase.txt").exists());
        assert!(dst_dir.join("custom_dicts/my_words.dict.yaml").exists());
        assert!(dst_dir.join("lua/custom/jt_zt.lua").exists());
        assert!(dst_dir.join("weaseltune_custom_patches.json").exists());
        assert!(!dst_dir.join("custom_dicts/wanxiang/legacy.dict.yaml").exists());
        assert!(!dst_dir.join("typing_stats.jsonl").exists());

        let _ = std::fs::remove_dir_all(&src_dir);
        let _ = std::fs::remove_dir_all(&dst_dir);
        let _ = std::fs::remove_file(&zip_path);
    }

    #[test]
    fn test_shi_emoji_extract_and_patch_no_duplicate_keys() {
        use std::io::Write;

        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_shi_emoji_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 1. 构造模拟运行时 ZIP（含杂项 README / .example，应只解压 lua/shi_emoji/）
        let runtime_zip = temp_dir.join("runtime.zip");
        {
            let f = std::fs::File::create(&runtime_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("README.md", opts).unwrap();
            zw.write_all(b"readme").unwrap();
            zw.start_file("shi_emoji_phrase.custom.yaml.example", opts).unwrap();
            zw.write_all(b"example").unwrap();
            zw.start_file("lua/shi_emoji/filter.lua", opts).unwrap();
            zw.write_all(b"return {}").unwrap();
            zw.start_file("lua/shi_emoji/processor.lua", opts).unwrap();
            zw.write_all(b"return {}").unwrap();
            zw.finish().unwrap();
        }
        let (extracted, _) = schema_store::extract_shi_emoji_zip(&runtime_zip, &temp_dir).unwrap();
        assert_eq!(extracted.len(), 2);
        assert!(temp_dir.join("lua/shi_emoji/filter.lua").exists());
        assert!(temp_dir.join("lua/shi_emoji/processor.lua").exists());
        assert!(!temp_dir.join("README.md").exists());
        assert!(!temp_dir.join("shi_emoji_phrase.custom.yaml.example").exists());

        // 2. 兼容 GitHub 源码包层级 rime-shi-emoji-main/rime/lua/shi_emoji/
        let src_zip = temp_dir.join("src.zip");
        {
            let f = std::fs::File::create(&src_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("rime-shi-emoji-main/rime/lua/shi_emoji/settings.lua", opts).unwrap();
            zw.write_all(b"return {}").unwrap();
            zw.finish().unwrap();
        }
        let (src_extracted, _) = schema_store::extract_shi_emoji_zip(&src_zip, &temp_dir).unwrap();
        assert_eq!(src_extracted, vec!["lua/shi_emoji/settings.lua".to_string()]);
        assert!(temp_dir.join("lua/shi_emoji/settings.lua").exists());

        // 3. 本地检测状态
        let catalog = schema_store::get_catalog_with_local_state(u_str);
        let item = catalog.iter().find(|i| i.id == "shi_emoji").unwrap();
        assert_eq!(item.kind, "plugin");
        assert!(item.detected_locally);

        // 4. 同时启用 4 大方案家族 + 自定义 Lua filter/translator/processor + 诗Emoji
        std::fs::write(temp_dir.join("rime_ice.schema.yaml"), "schema:\n  schema_id: rime_ice\n").unwrap();
        std::fs::write(temp_dir.join("rime_frost.schema.yaml"), "schema:\n  schema_id: rime_frost\n").unwrap();
        std::fs::write(temp_dir.join("rime_mint.schema.yaml"), "schema:\n  schema_id: rime_mint\n").unwrap();
        std::fs::write(temp_dir.join("wanxiang.schema.yaml"), "schema:\n  schema_id: wanxiang\n").unwrap();

        patcher::save_custom_lua_script(
            u_str,
            "my_f",
            "local M = {}\nfunction M.func(input) for c in input:iter() do yield(c) end end\nreturn M\n",
            "filter",
            true,
            "custom filter",
        ).unwrap();
        patcher::save_custom_lua_script(
            u_str,
            "my_t",
            "local M = {}\nfunction M.func(input, seg) end\nreturn M\n",
            "translator",
            true,
            "custom translator",
        ).unwrap();
        patcher::save_custom_lua_script(
            u_str,
            "my_p",
            "local M = {}\nfunction M.func(key, env) return 2 end\nreturn M\n",
            "processor",
            true,
            "custom processor",
        ).unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        assert!(cfg.shi_emoji_installed);
        assert!(!cfg.shi_emoji.enabled, "默认应为关闭状态");
        cfg.shi_emoji = patcher::ShiEmojiConfig {
            enabled: true,
            default_state: "remember".to_string(),
            tier: "divergent".to_string(),
            zero_key: true,
            emoji_only: true,
            skin: "medium".to_string(),
            gender: "female".to_string(),
            adult: false,
        };
        patcher::save_unified_config(u_str, cfg).unwrap();

        // 校验 default.custom.yaml
        let def_yaml = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        patcher::validate_yaml(&def_yaml, "default.custom.yaml").unwrap();
        assert!(def_yaml.contains("\"switcher/save_options/+\":\n    - shi_emoji"));
        assert!(!def_yaml.contains("shi_emoji/reset"), "记忆模式下不应给 shi_emoji 总开关加 reset");

        // 校验 4 大方案补丁均无重复键且配置完整
        for fname in &[
            "rime_ice.custom.yaml",
            "rime_frost.custom.yaml",
            "rime_mint.custom.yaml",
            "wanxiang.custom.yaml",
        ] {
            let content = std::fs::read_to_string(temp_dir.join(fname)).unwrap();
            patcher::validate_yaml(&content, fname).unwrap();
            assert_eq!(content.matches("\"engine/filters/+\":").count(), 1, "{} engine/filters/+ 应唯一", fname);
            assert_eq!(content.matches("\"engine/processors/@before 0\":").count(), 1, "{} processor @before 0 应唯一", fname);
            assert_eq!(content.matches("\"switches/+\":").count(), 1, "{} switches/+ 应唯一", fname);
            assert!(content.contains("lua_filter@*custom.my_f"), "{}", fname);
            assert!(content.contains("lua_filter@*shi_emoji.filter"), "{}", fname);
            assert!(content.contains("lua_processor@*shi_emoji.processor"), "{}", fname);
            assert!(content.contains("\"shi_emoji/tier\": divergent"), "{}", fname);
            assert!(content.contains("\"shi_emoji/zero_key\": true"), "{}", fname);
            assert!(content.contains("\"shi_emoji/emoji_only\": true"), "{}", fname);
            assert!(content.contains("\"shi_emoji/skin\": medium"), "{}", fname);
            assert!(content.contains("\"shi_emoji/gender\": female"), "{}", fname);
            assert!(content.contains("\"shi_emoji/adult\": false"), "{}", fname);
            assert!(content.contains("states: [诗Emoji关, 诗Emoji开]"), "{}", fname);
            assert!(!content.contains("name: shi_emoji\n      reset:"), "{} 记忆模式下不应含 reset", fname);
        }

        // 校验 default_state = "on" -> reset: 1 且不写入 save_options
        let mut cfg_on = patcher::load_unified_config(u_str);
        cfg_on.shi_emoji.default_state = "on".to_string();
        patcher::save_unified_config(u_str, cfg_on).unwrap();
        let def_on = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(!def_on.contains("switcher/save_options/+"));
        let ice_on = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        patcher::validate_yaml(&ice_on, "rime_ice.custom.yaml").unwrap();
        assert!(ice_on.contains("- name: shi_emoji\n      reset: 1\n      states: [诗Emoji关, 诗Emoji开]"));

        // 校验 default_state = "off" -> reset: 0 且不写入 save_options
        let mut cfg_off = patcher::load_unified_config(u_str);
        cfg_off.shi_emoji.default_state = "off".to_string();
        patcher::save_unified_config(u_str, cfg_off).unwrap();
        let def_off = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(!def_off.contains("switcher/save_options/+"));
        let ice_off = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        patcher::validate_yaml(&ice_off, "rime_ice.custom.yaml").unwrap();
        assert!(ice_off.contains("- name: shi_emoji\n      reset: 0\n      states: [诗Emoji关, 诗Emoji开]"));

        // 薄荷拼音 translator 顺延至 @before 1，不与 custom_phrase 冲突
        let mint_yaml = std::fs::read_to_string(temp_dir.join("rime_mint.custom.yaml")).unwrap();
        assert!(mint_yaml.contains("\"engine/translators/@before 0\": table_translator@custom_phrase"));
        assert!(mint_yaml.contains("\"engine/translators/@before 1\": lua_translator@*custom.my_t"));

        // 5. 卸载插件后清理目录，再次保存不再挂载缺失 Lua
        let mut manifest = schema_store::InstalledSchemaManifest::default();
        let removed = schema_store::uninstall_item_files_internal(u_str, "shi_emoji", &mut manifest);
        assert!(removed >= 3);
        assert!(!temp_dir.join("lua/shi_emoji").exists());

        let reloaded = patcher::load_unified_config(u_str);
        assert!(!reloaded.shi_emoji_installed);
        assert!(reloaded.shi_emoji.enabled, "偏好仍保留在元数据中便于重装恢复");
        patcher::save_unified_config(u_str, reloaded).unwrap();
        let ice_after = std::fs::read_to_string(temp_dir.join("rime_ice.custom.yaml")).unwrap();
        assert!(!ice_after.contains("shi_emoji.filter"), "插件已卸载时不得继续挂载缺失滤镜");
        assert!(!ice_after.contains("shi_emoji.processor"), "插件已卸载时不得继续挂载缺失处理器");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_schema_list_self_heals_after_clean_switch() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_schema_heal_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 模拟：default.custom.yaml 仍指向已被卸载的 rime_ice，磁盘上只剩 wanxiang.schema.yaml
        std::fs::write(
            temp_dir.join("default.custom.yaml"),
            "patch:\n  \"menu/page_size\": 5\n  schema_list:\n    - schema: rime_ice\n",
        )
        .unwrap();
        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\n",
        )
        .unwrap();

        // 1. scan_actual_installed_schemas 应自动启用 wanxiang，绝不返回全 false
        let scanned = patcher::scan_actual_installed_schemas(u_str);
        let wx = scanned.iter().find(|s| s.id == "wanxiang").unwrap();
        assert!(wx.enabled, "旧方案被删后应自动激活磁盘上的 wanxiang");

        // 2. repair_default_schema_list 应把失效的 rime_ice 修复为 wanxiang，且保留 menu/page_size
        let changed = patcher::repair_default_schema_list(u_str).unwrap();
        assert!(changed);
        let repaired = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        patcher::validate_yaml(&repaired, "default.custom.yaml").unwrap();
        assert!(repaired.contains("wanxiang"));
        assert!(!repaired.contains("rime_ice"));
        assert!(repaired.contains("menu/page_size"));

        // 3. save_unified_config 即使前端误传所有方案 enabled: false，也绝不写入空 schema_list
        let mut cfg = patcher::load_unified_config(u_str);
        for s in &mut cfg.schemas {
            s.enabled = false;
        }
        patcher::save_unified_config(u_str, cfg).unwrap();
        let saved = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved, "default.custom.yaml").unwrap();
        assert!(saved.contains("- schema: wanxiang"), "绝不允许生成空 schema_list");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_left_by_syllable_roundtrip() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!(
            "weaseltune_left_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let user = dir.to_str().unwrap();
        for id in ["rime_ice", "wanxiang", "rime_mint"] {
            fs::write(dir.join(format!("{id}.schema.yaml")), format!(
                "schema:\n  schema_id: {id}\nnavigator:\n  bindings:\n    Left: left_by_char_no_loop\n"
            )).unwrap();
        }
        fs::write(dir.join("default.custom.yaml"),
            "patch:\n  schema_list: [{schema: rime_ice}, {schema: wanxiang}]\n  navigator/bindings/Right: right_by_char\n").unwrap();
        fs::write(dir.join("rime_ice.custom.yaml"),
            "patch:\n  navigator/bindings/Shift+Left: left_by_syllable\n").unwrap();
        fs::write(dir.join("wanxiang.custom.yaml"),
            "patch:\n  navigator/bindings: {Left: noop, Right: right_by_char}\n").unwrap();
        fs::write(dir.join("rime_mint.custom.yaml"),
            "patch:\n  navigator/bindings/Left: left_by_syllable\n").unwrap();

        let mut config = load_unified_config(user);
        let keys = &config.key_bindings.left_by_syllable;
        assert_eq!(keys["rime_ice"], Some(false));
        assert_eq!(keys["wanxiang"], None);
        config.key_bindings.left_by_syllable_changes.insert("rime_ice".into(), true);
        save_unified_config(user, config).unwrap();

        let patch = |id: &str| {
            let text = fs::read_to_string(dir.join(format!("{id}.custom.yaml"))).unwrap();
            serde_yaml::from_str::<serde_yaml::Value>(&text).unwrap()["patch"].clone()
        };
        let left = "navigator/bindings/Left";
        assert_eq!(patch("rime_ice")[left], "left_by_syllable");
        let mut reloaded = load_unified_config(user);
        assert_eq!(reloaded.key_bindings.left_by_syllable["rime_ice"], Some(true));
        reloaded.key_bindings.left_by_syllable_changes.insert("rime_ice".into(), false);
        save_unified_config(user, reloaded).unwrap();

        assert!(patch("rime_ice").get(left).is_none());
        assert_eq!(patch("rime_ice")["navigator/bindings/Shift+Left"], "left_by_syllable");
        assert_eq!(patch("default")["navigator/bindings/Right"], "right_by_char");
        assert_eq!(patch("wanxiang")["navigator/bindings"]["Left"], "noop");
        assert_eq!(patch("rime_mint")[left], "left_by_syllable");
        let unchanged = load_unified_config(user);
        assert_eq!(unchanged.key_bindings.left_by_syllable["rime_ice"], Some(false));

        // 加载后另行编辑的导航键，不应因保存其他选项而丢失。
        fs::write(dir.join("rime_ice.custom.yaml"),
            "patch:\n  navigator/bindings/Left: left_by_syllable\n").unwrap();
        fs::write(dir.join("wanxiang.custom.yaml"),
            "patch:\n  navigator/bindings/+: {Left: noop}\n").unwrap();
        save_unified_config(user, unchanged).unwrap();
        assert_eq!(patch("rime_ice")[left], "left_by_syllable");
        assert_eq!(patch("wanxiang")["navigator/bindings/+"]["Left"], "noop");
        assert_eq!(load_unified_config(user).key_bindings.left_by_syllable["wanxiang"], None);

        // 另一方案在保存前被改成替换语法，不应部分写入这批变更。
        let mut pending = load_unified_config(user);
        pending.key_bindings.left_by_syllable_changes.insert("rime_ice".into(), false);
        pending.key_bindings.left_by_syllable_changes.insert("wanxiang".into(), true);
        fs::write(dir.join("wanxiang.custom.yaml"),
            "patch:\n  navigator/bindings/Left/=: noop\n").unwrap();
        assert!(save_unified_config(user, pending).is_err());
        assert_eq!(patch("rime_ice")[left], "left_by_syllable");
        assert_eq!(patch("wanxiang")["navigator/bindings/Left/="], "noop");
        assert_eq!(load_unified_config(user).key_bindings.left_by_syllable["wanxiang"], None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_unchecked_paging_keys_removed_from_key_binder() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_paging_keys_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("build")).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("rime_ice.schema.yaml"),
            "schema:\n  schema_id: rime_ice\n  name: 雾凇拼音\n",
        )
        .unwrap();
        std::fs::write(
            temp_dir.join("build/rime_ice.schema.yaml"),
            r#"key_binder:
  bindings:
    - { when: composing, accept: Tab, send: Shift+Right }
    - { when: has_menu, accept: minus, send: Page_Up }
    - { when: has_menu, accept: equal, send: Page_Down }
    - { when: has_menu, accept: comma, send: Page_Up }
    - { when: has_menu, accept: period, send: Page_Down }
    - { when: always, accept: "Control+Shift+E", toggle: dict_comment }
    - { when: composing, accept: KP_0, send: 0 }
    - { when: has_menu, accept: comma, send: Page_Up }
"#,
        )
        .unwrap();

        // 1. 仅保留 comma_period，取消 minus_equal
        let yaml_block = patcher::build_effective_page_keys_yaml(
            u_str,
            "rime_ice",
            &["comma_period".to_string()],
        );
        let full = format!("patch:\n{}", yaml_block);
        patcher::validate_yaml(&full, "rime_ice.custom.yaml").unwrap();
        assert!(full.contains("\"key_binder/import_preset\": ~"), "应清空 import_preset 防止 default.yaml 重新合并默认 -/=");
        assert!(full.contains("\"key_binder/bindings\":"), "应直接覆写 bindings 以清除默认 -/=");
        assert!(full.contains("accept: \"KP_0\", send: 0"), "应完整保留数字型 send: 0");
        assert!(!full.contains("accept: minus"), "取消勾选后不应保留 minus 翻页");
        assert!(!full.contains("accept: equal"), "取消勾选后不应保留 equal 翻页");
        assert_eq!(full.matches("accept: comma").count(), 1, "comma 翻页应去重为 1 条");
        assert!(full.contains("accept: \"Tab\""), "应保留 Tab 等其他快捷键");
        assert!(full.contains("toggle: \"dict_comment\""), "应保留其他功能开关");

        // 2. 全部取消勾选时应能保存并在重新加载后保持为空
        let mut cfg = patcher::load_unified_config(u_str);
        cfg.key_bindings.page_up_down_keys = vec![];
        patcher::save_unified_config(u_str, cfg).unwrap();
        let reloaded = patcher::load_unified_config(u_str);
        assert!(reloaded.key_bindings.page_up_down_keys.is_empty(), "全部取消后重载仍应为空");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_weasel_lossless_merge_and_backup_restore_heal() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_issue9_backup_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        // 1. 模拟小狼毫 0.18.0 在 weasel.custom.yaml 中写入了 WeaselTune 未接管的键 + 独立暗色皮肤 + 扩展配色子字段 + 托盘图标
        std::fs::write(
            temp_dir.join("weasel.custom.yaml"),
            r#"patch:
  "style/color_scheme": "wechat_green"
  "style/color_scheme_dark": "nord"
  "style/display_tray_icon": true
  "style/antialias_mode": "cleartype"
  "style/mark_text": "▎"
  "style/layout/hilite_padding": 4
  "preset_color_schemes/wechat_green/candidate_back_color": 0xfff8f8f8
  "preset_color_schemes/wechat_green/hilited_label_color": 0xff00aa00
  "preset_color_schemes/deleted_skin/candidate_back_color": 0xff112233
"#,
        )
        .unwrap();
        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\n",
        )
        .unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        assert_eq!(cfg.style.color_scheme_dark.as_deref(), Some("nord"));
        assert!(cfg.style.display_tray_icon, "应读取磁盘上已开启的 display_tray_icon");
        // 模拟用户删除了 deleted_skin（只保留 wechat_green）
        cfg.preset_schemes.retain(|s| s.id != "deleted_skin");
        cfg.style.color_scheme = "aqua".to_string();
        cfg.style.color_scheme_dark = None; // 未传时也应保留磁盘原暗色皮肤
        patcher::save_unified_config(u_str, cfg).unwrap();

        let saved_weasel = std::fs::read_to_string(temp_dir.join("weasel.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved_weasel, "weasel.custom.yaml").unwrap();
        assert!(saved_weasel.contains("\"style/color_scheme\": \"aqua\""));
        assert!(saved_weasel.contains("\"style/color_scheme_dark\": \"nord\""));
        assert!(saved_weasel.contains("\"style/display_tray_icon\": true"), "不应硬编码覆盖 display_tray_icon 为 false");
        assert!(saved_weasel.contains("style/antialias_mode"));
        assert!(saved_weasel.contains("style/mark_text"));
        assert!(saved_weasel.contains("style/layout/hilite_padding"));
        assert!(saved_weasel.contains("preset_color_schemes/wechat_green/candidate_back_color"));
        assert!(saved_weasel.contains("preset_color_schemes/wechat_green/hilited_label_color"));
        assert!(!saved_weasel.contains("deleted_skin"), "已删除皮肤的扩展字段不应被复活");

        // 2. 模拟旧备份快照包含已删除的 rime_ice，恢复后应自动修复为磁盘上存在的 wanxiang
        let snap_id = "20261201_000000_old_ice";
        let snap_dir = backup::get_backups_dir(u_str).join(snap_id);
        std::fs::create_dir_all(&snap_dir).unwrap();
        std::fs::write(
            snap_dir.join("default.custom.yaml"),
            "patch:\n  schema_list:\n    - schema: rime_ice\n",
        )
        .unwrap();

        let restore_msg = backup::restore_snapshot(u_str, snap_id).unwrap();
        assert!(restore_msg.contains("schema_list"), "应提示已自动修复 schema_list: {}", restore_msg);
        let restored_def = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        patcher::validate_yaml(&restored_def, "default.custom.yaml").unwrap();
        assert!(restored_def.contains("wanxiang"));
        assert!(!restored_def.contains("rime_ice"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_save_weasel_config_leaves_schema_patches_untouched() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_weasel_only_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        let original_wx = "# user wanxiang patch\npatch:\n  \"translator/spelling_hints\": 30\n  \"switches/@9/reset\": 0\n";
        let original_def = "# user default patch\npatch:\n  schema_list:\n    - schema: wanxiang\n";
        std::fs::write(temp_dir.join("wanxiang.schema.yaml"), "schema:\n  schema_id: wanxiang\n").unwrap();
        std::fs::write(temp_dir.join("wanxiang.custom.yaml"), original_wx).unwrap();
        std::fs::write(temp_dir.join("default.custom.yaml"), original_def).unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        assert!(!cfg.rime_ice_toggles.spelling_hints, "万象 translator/spelling_hints: 30 且 tone_hint reset=0 时不应误判为开启注音");
        cfg.style.color_scheme = "nord".to_string();
        cfg.style.color_scheme_dark = Some("aqua".to_string());
        // 即使内存中 spelling_hints 被误设为 true，仅保存外观也绝不能改动 wanxiang.custom.yaml / default.custom.yaml
        cfg.rime_ice_toggles.spelling_hints = true;
        patcher::save_weasel_config(u_str, &cfg).unwrap();

        let weasel_after = std::fs::read_to_string(temp_dir.join("weasel.custom.yaml")).unwrap();
        assert!(weasel_after.contains("\"style/color_scheme\": \"nord\""));
        assert!(weasel_after.contains("\"style/color_scheme_dark\": \"aqua\""));
        assert_eq!(
            std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap(),
            original_wx,
            "仅保存皮肤时绝不应修改 wanxiang.custom.yaml（未显式覆写 menu/page_size）"
        );
        let default_after = std::fs::read_to_string(temp_dir.join("default.custom.yaml")).unwrap();
        assert!(
            default_after.contains("\"menu/page_size\": 5"),
            "仅保存皮肤时应同步写入 default.custom.yaml 的 menu/page_size，使候选词个数滑块生效"
        );
        assert!(
            default_after.contains("schema_list:\n    - schema: wanxiang\n"),
            "同步 menu/page_size 时必须无损保留 default.custom.yaml 的 schema_list"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_wanxiang_preserves_speller_algebra_for_slash_switch() {
        let temp_dir = std::env::temp_dir().join(format!(
            "weaseltune_test_wx_algebra_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("wanxiang_pro.schema.yaml"),
            "schema:\n  schema_id: wanxiang_pro\n  name: 万象拼音Pro\n",
        )
        .unwrap();
        std::fs::write(
            temp_dir.join("wanxiang_pro.custom.yaml"),
            r#"patch:
  "speller/algebra":
    - wanxiang_algebra:/pro/自然码
    - wanxiang_algebra:/pro/直接辅助
"#,
        )
        .unwrap();

        let cfg = patcher::load_unified_config(u_str);
        patcher::save_unified_config(u_str, cfg).unwrap();

        let saved = std::fs::read_to_string(temp_dir.join("wanxiang_pro.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved, "wanxiang_pro.custom.yaml").unwrap();
        assert!(saved.contains("wanxiang_algebra:/pro/自然码"), "应保留万象双拼规则供 /zrm 切换");
        assert!(saved.contains("wanxiang_algebra:/pro/直接辅助"), "应保留万象辅助码规则供 /jjf /zjf 切换");
        assert!(!saved.contains("\"speller/algebra/+\":"), "双拼布局下不应注入全拼模糊音");

        // 模拟全新安装 wanxiang 基础版（真实 wanxiang.schema.yaml 使用 algebra.__patch 映射格式）
        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\nspeller:\n  algebra:\n    __patch:\n      - wanxiang_algebra:/base/全拼\n",
        )
        .unwrap();
        let cfg2 = patcher::load_unified_config(u_str);
        patcher::save_unified_config(u_str, cfg2).unwrap();
        let saved_base = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved_base, "wanxiang.custom.yaml").unwrap();
        assert!(
            saved_base.contains("  speller/algebra:\n    __patch:\n      - wanxiang_algebra:/base/全拼"),
            "全新基础版应以官方 speller/algebra.__patch 映射格式写入 wanxiang_algebra 规则: {}",
            saved_base
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_wanxiang_engine_toggles_roundtrip() {
        let temp_dir = std::env::temp_dir().join("weaseltune_test_wx_engine_toggles");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let u_str = temp_dir.to_str().unwrap();

        std::fs::write(
            temp_dir.join("wanxiang.schema.yaml"),
            "schema:\n  schema_id: wanxiang\n  name: 万象拼音\nspeller:\n  algebra:\n    __patch:\n      - wanxiang_algebra:/base/全拼\n",
        )
        .unwrap();

        let mut cfg = patcher::load_unified_config(u_str);
        cfg.rime_ice_toggles.wx_enable_completion = false;
        cfg.rime_ice_toggles.wx_english_completion = false;
        cfg.rime_ice_toggles.wx_english_spacing = "off".to_string();
        cfg.rime_ice_toggles.wx_slash_symbols = false;
        cfg.rime_ice_toggles.wx_partial_commit = false;
        cfg.rime_ice_toggles.wx_auto_phrase = false;
        cfg.rime_ice_toggles.wx_url_email_recognizer = false;

        patcher::save_unified_config(u_str, cfg).unwrap();

        let saved = std::fs::read_to_string(temp_dir.join("wanxiang.custom.yaml")).unwrap();
        patcher::validate_yaml(&saved, "wanxiang.custom.yaml").unwrap();
        assert!(saved.contains("\"translator/enable_completion\": false"));
        assert!(saved.contains("\"wanxiang_english/enable_completion\": false"));
        assert!(saved.contains("\"wanxiang_english/english_spacing\": \"off\""));
        assert!(saved.contains("\"recognizer/patterns/punct\": \"\""));
        assert!(saved.contains("\"partial_commit/control_digits\": false"));
        assert!(saved.contains("\"translator/core_word_length\": 0"));
        assert!(saved.contains("\"recognizer/patterns/url\": \"\""));

        let reloaded = patcher::load_unified_config(u_str);
        assert!(!reloaded.rime_ice_toggles.wx_enable_completion);
        assert!(!reloaded.rime_ice_toggles.wx_english_completion);
        assert_eq!(reloaded.rime_ice_toggles.wx_english_spacing, "off");
        assert!(!reloaded.rime_ice_toggles.wx_slash_symbols);
        assert!(!reloaded.rime_ice_toggles.wx_partial_commit);
        assert!(!reloaded.rime_ice_toggles.wx_auto_phrase);
        assert!(!reloaded.rime_ice_toggles.wx_url_email_recognizer);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
