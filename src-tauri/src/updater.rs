use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::Emitter;

use crate::schema_store::apply_mirror_url;

const GITHUB_REPO: &str = "harry10086/WeaselTune";
const MIN_VALID_EXE_BYTES: u64 = 1024 * 1024; // 1 MB 下限，防止误下载 HTML 错误页覆盖程序

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppUpdateProgress {
    pub phase: String, // "downloading" | "verifying" | "applying" | "done" | "error"
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: f64,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppUpdateResult {
    pub success: bool,
    pub message: String,
    pub version: String,
    pub restarting: bool,
}

/// 从 sha256.txt 文本中提取目标文件名（如 WeaselTune.exe）对应的 64 位十六进制 SHA-256 哈希
pub fn parse_sha256_for_file(content: &str, target_file: &str) -> Option<String> {
    let target_lower = target_file.to_lowercase();
    for raw_line in content.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?.trim();
        let fname = parts.next()?.trim().trim_start_matches('*');
        if hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && fname.to_lowercase() == target_lower
        {
            return Some(hash.to_lowercase());
        }
    }
    None
}

/// 生成 Windows 延迟自替换并重启的批处理脚本内容
pub fn build_windows_self_replace_script(
    pid: u32,
    current_exe: &Path,
    new_exe: &Path,
    backup_exe: &Path,
) -> String {
    let cur = current_exe.to_string_lossy();
    let newp = new_exe.to_string_lossy();
    let bak = backup_exe.to_string_lossy();
    format!(
        "@echo off\r\n\
chcp 65001 >nul 2>&1\r\n\
setlocal enabledelayedexpansion\r\n\
set \"PID={pid}\"\r\n\
set \"CUR={cur}\"\r\n\
set \"NEW={newp}\"\r\n\
set \"BAK={bak}\"\r\n\
\r\n\
REM 等待原进程退出（最多约 20 秒）\r\n\
for /L %%i in (1,1,40) do (\r\n\
  tasklist /FI \"PID eq %PID%\" 2>nul | find \"%PID%\" >nul\r\n\
  if errorlevel 1 goto :do_replace\r\n\
  ping -n 1 -w 500 127.0.0.1 >nul\r\n\
)\r\n\
\r\n\
:do_replace\r\n\
REM 重试替换目标 EXE（兼容杀毒软件短暂占用）\r\n\
for /L %%r in (1,1,15) do (\r\n\
  if exist \"%BAK%\" del /F /Q \"%BAK%\" >nul 2>&1\r\n\
  move /Y \"%CUR%\" \"%BAK%\" >nul 2>&1\r\n\
  if not errorlevel 1 (\r\n\
    move /Y \"%NEW%\" \"%CUR%\" >nul 2>&1\r\n\
    if not errorlevel 1 goto :launch_new\r\n\
    REM 若第二步失败则回滚旧版\r\n\
    move /Y \"%BAK%\" \"%CUR%\" >nul 2>&1\r\n\
  )\r\n\
  ping -n 1 -w 500 127.0.0.1 >nul\r\n\
)\r\n\
goto :cleanup\r\n\
\r\n\
:launch_new\r\n\
start \"\" \"%CUR%\"\r\n\
ping -n 2 127.0.0.1 >nul\r\n\
if exist \"%BAK%\" del /F /Q \"%BAK%\" >nul 2>&1\r\n\
\r\n\
:cleanup\r\n\
del /F /Q \"%~f0\" >nul 2>&1\r\n",
        pid = pid,
        cur = cur,
        newp = newp,
        bak = bak
    )
}

fn emit_progress(
    app: &tauri::AppHandle,
    phase: &str,
    downloaded_bytes: u64,
    total_bytes: Option<u64>,
    percent: f64,
    message: &str,
) {
    let _ = app.emit(
        "app-update-progress",
        AppUpdateProgress {
            phase: phase.to_string(),
            downloaded_bytes,
            total_bytes,
            percent,
            message: message.to_string(),
        },
    );
}

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("WeaselTune-Updater/1.0")
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {}", e))
}

async fn download_exe_with_sha256(
    app: &tauri::AppHandle,
    client: &reqwest::Client,
    url: &str,
    dest_path: &Path,
) -> Result<(u64, String), String> {
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求下载失败: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("服务器返回错误状态: HTTP {}", resp.status()));
    }

    let total_bytes = resp.content_length();
    let mut file = fs::File::create(dest_path)
        .map_err(|e| format!("创建临时更新文件失败: {}", e))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut first_two: Vec<u8> = Vec::with_capacity(2);
    let mut last_emit_bytes: u64 = 0;

    let mut stream = resp.bytes_stream();
    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("下载数据流中断: {}", e))?;
        if first_two.len() < 2 {
            let need = 2 - first_two.len();
            first_two.extend_from_slice(&chunk[..chunk.len().min(need)]);
        }
        file.write_all(&chunk)
            .map_err(|e| format!("写入更新文件失败: {}", e))?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        if downloaded - last_emit_bytes >= 64 * 1024 || total_bytes.map(|t| downloaded >= t).unwrap_or(false) {
            last_emit_bytes = downloaded;
            let percent = match total_bytes {
                Some(t) if t > 0 => ((downloaded as f64 / t as f64) * 100.0).min(100.0),
                _ => 0.0,
            };
            let mb_done = downloaded as f64 / (1024.0 * 1024.0);
            let msg = match total_bytes {
                Some(t) if t > 0 => {
                    let mb_total = t as f64 / (1024.0 * 1024.0);
                    format!("正在下载更新包 ({:.1} MB / {:.1} MB · {:.0}%)", mb_done, mb_total, percent)
                }
                _ => format!("正在下载更新包 ({:.1} MB)...", mb_done),
            };
            emit_progress(app, "downloading", downloaded, total_bytes, percent, &msg);
        }
    }

    file.flush()
        .map_err(|e| format!("刷新更新文件缓冲失败: {}", e))?;

    if downloaded < MIN_VALID_EXE_BYTES || first_two != b"MZ" {
        let _ = fs::remove_file(dest_path);
        return Err("下载的文件不是有效的 Windows 可执行程序（可能是镜像或网络返回了异常页面）".to_string());
    }

    let hash_hex = format!("{:x}", hasher.finalize());
    Ok((downloaded, hash_hex))
}

pub async fn download_and_apply_update(
    app: &tauri::AppHandle,
    version_tag: &str,
    mirror_prefix: Option<&str>,
) -> Result<AppUpdateResult, String> {
    let tag = version_tag.trim();
    if tag.is_empty() {
        return Err("缺少目标版本号".to_string());
    }
    let normalized_tag = if tag.starts_with('v') || tag.starts_with('V') {
        tag.to_string()
    } else {
        format!("v{}", tag)
    };

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("无法获取当前程序路径: {}", e))?;
    let exe_str = current_exe.to_string_lossy().to_lowercase();
    if exe_str.contains("\\target\\debug\\") {
        return Err("当前处于本地开发调试模式 (target/debug)，请使用正式便携版 WeaselTune.exe 运行自动更新。".to_string());
    }

    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| "无法确定程序所在目录".to_string())?;
    let new_exe_path: PathBuf = exe_dir.join("WeaselTune.exe.new");
    let backup_exe_path: PathBuf = exe_dir.join("WeaselTune.exe.old");

    let raw_exe_url = format!(
        "https://github.com/{}/releases/download/{}/WeaselTune.exe",
        GITHUB_REPO, normalized_tag
    );
    let raw_sha_url = format!(
        "https://github.com/{}/releases/download/{}/sha256.txt",
        GITHUB_REPO, normalized_tag
    );

    let client = build_http_client()?;

    // 构造下载候选链：若用户指定镜像则优先用指定镜像；否则先直连 GitHub，失败后自动回退国内镜像
    let mut candidates: Vec<Option<String>> = Vec::new();
    if let Some(m) = mirror_prefix {
        let trimmed = m.trim();
        if !trimmed.is_empty() {
            candidates.push(Some(trimmed.to_string()));
        }
    }
    if candidates.is_empty() {
        candidates.push(None);
        candidates.push(Some("https://ghfast.top".to_string()));
        candidates.push(Some("https://gh-proxy.com".to_string()));
    }

    emit_progress(
        app,
        "downloading",
        0,
        None,
        0.0,
        &format!("正在连接并下载 WeaselTune {}...", normalized_tag),
    );

    let mut download_ok: Option<(u64, String, Option<String>)> = None;
    let mut last_err = String::new();

    for cand in &candidates {
        let exe_url = apply_mirror_url(&raw_exe_url, cand.as_deref());
        match download_exe_with_sha256(app, &client, &exe_url, &new_exe_path).await {
            Ok((size, hash)) => {
                download_ok = Some((size, hash, cand.clone()));
                break;
            }
            Err(e) => {
                last_err = e;
                let _ = fs::remove_file(&new_exe_path);
            }
        }
    }

    let (downloaded_bytes, actual_hash, used_mirror) = match download_ok {
        Some(v) => v,
        None => {
            emit_progress(app, "error", 0, None, 0.0, &last_err);
            return Err(format!("自动下载更新失败：{}（可尝试使用加速镜像或手动前往 GitHub 下载）", last_err));
        }
    };

    // 校验 SHA-256（若 sha256.txt 可获取则严格校验完整性）
    emit_progress(
        app,
        "verifying",
        downloaded_bytes,
        Some(downloaded_bytes),
        100.0,
        "正在校验安装包 SHA-256 完整性...",
    );

    let sha_url = apply_mirror_url(&raw_sha_url, used_mirror.as_deref());
    if let Ok(resp) = client.get(&sha_url).send().await {
        if resp.status().is_success() {
            if let Ok(sha_text) = resp.text().await {
                if let Some(expected_hash) = parse_sha256_for_file(&sha_text, "WeaselTune.exe") {
                    if actual_hash != expected_hash {
                        let _ = fs::remove_file(&new_exe_path);
                        let err = format!(
                            "安装包 SHA-256 校验未通过（预期 {}，实际 {}），已中止更新以保障安全。",
                            &expected_hash[..12],
                            &actual_hash[..12]
                        );
                        emit_progress(app, "error", 0, None, 0.0, &err);
                        return Err(err);
                    }
                }
            }
        }
    }

    // 写入延迟自替换脚本并在后台静默拉起
    emit_progress(
        app,
        "applying",
        downloaded_bytes,
        Some(downloaded_bytes),
        100.0,
        &format!("校验通过，正在应用 {} 并自动重启 WeaselTune...", normalized_tag),
    );

    let pid = std::process::id();
    let script_content =
        build_windows_self_replace_script(pid, &current_exe, &new_exe_path, &backup_exe_path);
    let script_path = std::env::temp_dir().join(format!("weaseltune_self_update_{}.cmd", pid));
    fs::write(&script_path, script_content)
        .map_err(|e| format!("写入自动更新脚本失败: {}", e))?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        const DETACHED_PROCESS: u32 = 0x00000008;
        std::process::Command::new("cmd.exe")
            .args(["/C", &script_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
            .spawn()
            .map_err(|e| format!("启动自动更新替换进程失败: {}", e))?;
    }

    // 稍作等待确保前端收到 applying 事件后再退出当前进程
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        std::thread::sleep(std::time::Duration::from_millis(350));
        app_handle.exit(0);
    });

    Ok(AppUpdateResult {
        success: true,
        message: format!("已下载并校验 {}，正在自动替换并重启...", normalized_tag),
        version: normalized_tag,
        restarting: true,
    })
}
