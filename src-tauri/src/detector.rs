use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use winreg::enums::*;
use winreg::RegKey;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GrammarModelItem {
    pub name: String,
    pub filename: String,
    pub size_bytes: u64,
    pub size_formatted: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EnvironmentStatus {
    pub weasel_installed: bool,
    pub weasel_version: String,
    pub weasel_root: String,
    pub deployer_path: String,
    pub rime_user_dir: String,
    pub is_rime_ice_detected: bool,
    pub active_schema_id: String,
    pub active_schema_name: String,
    pub patch_files_found: Vec<String>,
    pub total_phrases_count: usize,
    pub recommended_phrase_file: String,
    pub is_double_pinyin: bool,
    pub available_grammar_models: Vec<GrammarModelItem>,
}

pub fn detect_weasel_paths() -> (Option<String>, Option<String>, Option<String>) {
    let mut weasel_root: Option<String> = None;
    let mut user_dir: Option<String> = None;

    let subkeys = [
        (HKEY_CURRENT_USER, r"Software\Rime\Weasel"),
        (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Rime\Weasel"),
        (HKEY_LOCAL_MACHINE, r"Software\Rime\Weasel"),
    ];

    for (hkey, subkey) in &subkeys {
        if let Ok(key) = RegKey::predef(*hkey).open_subkey(subkey) {
            if weasel_root.is_none() {
                if let Ok(val) = key.get_value::<String, _>("WeaselRoot") {
                    if !val.trim().is_empty() && Path::new(&val).exists() {
                        weasel_root = Some(val);
                    }
                }
            }
            if weasel_root.is_none() {
                if let Ok(val) = key.get_value::<String, _>("InstallDir") {
                    if !val.trim().is_empty() && Path::new(&val).exists() {
                        weasel_root = Some(val);
                    }
                }
            }
            if user_dir.is_none() {
                if let Ok(val) = key.get_value::<String, _>("RimeUserDir") {
                    if !val.trim().is_empty() && Path::new(&val).exists() {
                        user_dir = Some(val);
                    }
                }
            }
        }
    }

    if user_dir.is_none() {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let p = PathBuf::from(appdata).join("Rime");
            if p.exists() {
                user_dir = Some(p.to_string_lossy().to_string());
            }
        }
    }

    let mut deployer: Option<String> = None;
    if let Some(ref root) = weasel_root {
        let p = PathBuf::from(root).join("WeaselDeployer.exe");
        if p.exists() {
            deployer = Some(p.to_string_lossy().to_string());
        }
    }

    if deployer.is_none() {
        let candidates = [
            r"C:\Program Files\Rime\weasel-0.18.0\WeaselDeployer.exe",
            r"C:\Program Files\Rime\weasel-0.17.4\WeaselDeployer.exe",
            r"C:\Program Files\Rime\weasel-0.17.0\WeaselDeployer.exe",
            r"C:\Program Files\Rime\weasel-0.16.3\WeaselDeployer.exe",
            r"C:\Program Files\Rime\weasel-0.16.2\WeaselDeployer.exe",
            r"C:\Program Files\Rime\weasel-0.16.1\WeaselDeployer.exe",
            r"C:\Program Files\Rime\weasel-0.16.0\WeaselDeployer.exe",
            r"C:\Program Files (x86)\Rime\weasel-0.16.3\WeaselDeployer.exe",
            r"C:\Program Files (x86)\Rime\weasel-0.16.2\WeaselDeployer.exe",
            r"C:\Program Files (x86)\Rime\weasel-0.16.1\WeaselDeployer.exe",
            r"C:\Program Files (x86)\Rime\weasel-0.16.0\WeaselDeployer.exe",
            r"C:\Program Files\Rime\WeaselDeployer.exe",
            r"C:\Program Files (x86)\Rime\WeaselDeployer.exe",
        ];
        for c in &candidates {
            if Path::new(c).exists() {
                deployer = Some(c.to_string());
                if weasel_root.is_none() {
                    if let Some(parent) = Path::new(c).parent() {
                        weasel_root = Some(parent.to_string_lossy().to_string());
                    }
                }
                break;
            }
        }
    }

    (weasel_root, user_dir, deployer)
}

pub fn inspect_environment() -> EnvironmentStatus {
    let (weasel_root_opt, user_dir_opt, deployer_opt) = detect_weasel_paths();
    let weasel_installed = deployer_opt.is_some();
    let weasel_root = weasel_root_opt.unwrap_or_default();
    let deployer_path = deployer_opt.unwrap_or_default();
    let rime_user_dir = user_dir_opt.unwrap_or_else(|| {
        std::env::var("APPDATA")
            .map(|a| PathBuf::from(a).join("Rime").to_string_lossy().to_string())
            .unwrap_or_default()
    });

    let mut weasel_version = String::new();
    if !weasel_root.is_empty() {
        let p = Path::new(&weasel_root);
        if let Some(fname) = p.file_name() {
            let s = fname.to_string_lossy();
            if s.starts_with("weasel-") {
                weasel_version = s.replace("weasel-", "");
            }
        }
    }
    if weasel_version.is_empty() && weasel_installed {
        weasel_version = "0.17.x".to_string();
    }

    let user_path = Path::new(&rime_user_dir);
    let is_rime_ice_detected = user_path.join("rime_ice.schema.yaml").exists()
        || user_path.join("rime_frost.schema.yaml").exists()
        || user_path.join("rime_mint.schema.yaml").exists()
        || user_path.join("wanxiang.schema.yaml").exists()
        || Path::new(r"D:\GitHub\rime-ice\rime_ice.schema.yaml").exists();

    // 查找已存在的 custom.yaml 补丁文件
    let mut patch_files_found = Vec::new();
    if user_path.exists() {
        if let Ok(entries) = std::fs::read_dir(user_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(name) = path.file_name() {
                    let s = name.to_string_lossy();
                    if s.ends_with(".custom.yaml") {
                        patch_files_found.push(s.to_string());
                    }
                }
            }
        }
    }

    // 探测当前激活的输入方案
    let mut detected_id_opt: Option<String> = None;

    // 1. 优先从 default.custom.yaml 获取用户当前配置的第一方案
    let default_custom = user_path.join("default.custom.yaml");
    if default_custom.exists() {
        if let Ok(content) = std::fs::read_to_string(&default_custom) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(patch) = val.get("patch") {
                    if let Some(schema_list) = patch.get("schema_list").and_then(|l| l.as_sequence()) {
                        if let Some(first) = schema_list.first() {
                            if let Some(schema) = first.get("schema").and_then(|s| s.as_str()) {
                                detected_id_opt = Some(schema.to_string());
                            }
                        }
                    }
                    if detected_id_opt.is_none() {
                        if let Some(map) = patch.as_mapping() {
                            for (k, v) in map {
                                if let Some(k_str) = k.as_str() {
                                    if k_str.contains("schema_list") && k_str.contains("@0") {
                                        if let Some(s) = v.get("schema").and_then(|s| s.as_str()) {
                                            detected_id_opt = Some(s.to_string());
                                            break;
                                        } else if let Some(s) = v.as_str() {
                                            detected_id_opt = Some(s.to_string());
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. 其次从 default.yaml 获取默认第一方案
    if detected_id_opt.is_none() {
        let default_yaml = user_path.join("default.yaml");
        if default_yaml.exists() {
            if let Ok(content) = std::fs::read_to_string(&default_yaml) {
                if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                    if let Some(schema_list) = val.get("schema_list").and_then(|l| l.as_sequence()) {
                        if let Some(first) = schema_list.first() {
                            if let Some(schema) = first.get("schema").and_then(|s| s.as_str()) {
                                detected_id_opt = Some(schema.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. 再次从用户目录直接存在的方案文件推断
    if detected_id_opt.is_none() {
        let candidates = [
            ("rime_frost.schema.yaml", "rime_frost"),
            ("rime_mint.schema.yaml", "rime_mint"),
            ("wanxiang.schema.yaml", "wanxiang"),
            ("rime_ice.schema.yaml", "rime_ice"),
        ];
        for (file_name, id) in &candidates {
            if user_path.join(file_name).exists() {
                detected_id_opt = Some(id.to_string());
                break;
            }
        }
    }

    let active_schema_id = detected_id_opt.unwrap_or_else(|| "rime_ice".to_string());

    // 解析方案展示名称：优先从目标方案文件读 schema/name
    let mut active_schema_name = String::new();
    let schema_file = user_path.join(format!("{}.schema.yaml", active_schema_id));
    if schema_file.exists() {
        if let Ok(content) = std::fs::read_to_string(&schema_file) {
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(n) = val.get("schema").and_then(|s| s.get("name")).and_then(|v| v.as_str()) {
                    active_schema_name = n.to_string();
                }
            }
        }
    }

    if active_schema_name.is_empty() {
        active_schema_name = match active_schema_id.as_str() {
            "rime_frost" => "白霜拼音".to_string(),
            "rime_frost_double_pinyin" => "白霜·自然码双拼".to_string(),
            "rime_frost_double_pinyin_flypy" => "白霜·小鹤双拼".to_string(),
            "rime_frost_double_pinyin_mspy" => "白霜·微软双拼".to_string(),
            "rime_frost_double_pinyin_sogou" => "白霜·搜狗双拼".to_string(),
            "rime_frost_double_pinyin_ziguang" => "白霜·紫光双拼".to_string(),
            "rime_frost_double_pinyin_abc" => "白霜·智能ABC双拼".to_string(),
            "rime_frost_wubi86" => "白霜·五笔86".to_string(),
            "rime_frost_moqi_single_xh" => "白霜·墨奇音形".to_string(),
            "rime_mint" => "薄荷拼音".to_string(),
            "rime_mint_flypy" => "薄荷·小鹤双拼".to_string(),
            "wanxiang" => "万象拼音".to_string(),
            "wanxiang_t9" => "万象·九键拼音".to_string(),
            "wanxiang_t9i" => "万象·九键拼音i".to_string(),
            "wanxiang_english" => "万象·英文输入".to_string(),
            "rime_ice" => "雾凇拼音".to_string(),
            "double_pinyin_flypy" => "小鹤双拼".to_string(),
            "double_pinyin" => "自然码双拼".to_string(),
            "double_pinyin_mspy" => "微软双拼".to_string(),
            "melt_eng" => "英文输入".to_string(),
            "radical_pinyin" => "部件拆字".to_string(),
            "luna_pinyin" => "朙月拼音".to_string(),
            "terra_pinyin" => "地球拼音".to_string(),
            "wubi98_mint" => "五笔98·薄荷".to_string(),
            "wubi86_jidian" => "极点五笔86".to_string(),
            _ => active_schema_id.clone(),
        };
    }

    // 智能识别双拼方案与推荐的自定义短语文件
    let is_double_pinyin = crate::phrases::is_schema_double_pinyin(&active_schema_id, &rime_user_dir);
    let recommended_phrase_file = crate::phrases::get_recommended_phrase_file(&rime_user_dir, &active_schema_id);

    // 统计推荐短语文件的词条数（如果推荐文件不存在，万象方案优先回退 custom_phrase.dict.yaml，否则回退另一个 txt 文件）
    let mut recommended_phrase_file = recommended_phrase_file;
    let target_phrase_path = user_path.join(&recommended_phrase_file);
    let total_phrases_count = if target_phrase_path.exists() {
        crate::phrases::count_phrase_file_lines(&target_phrase_path)
    } else if active_schema_id.to_lowercase().contains("wanxiang")
        && user_path.join("custom_phrase.dict.yaml").exists()
    {
        recommended_phrase_file = "custom_phrase.dict.yaml".to_string();
        crate::phrases::count_phrase_file_lines(&user_path.join("custom_phrase.dict.yaml"))
    } else {
        let fallback_file = if recommended_phrase_file == "custom_phrase_double.txt" {
            "custom_phrase.txt"
        } else {
            "custom_phrase_double.txt"
        };
        crate::phrases::count_phrase_file_lines(&user_path.join(fallback_file))
    };

    let available_grammar_models = scan_grammar_models(&user_path);

    EnvironmentStatus {
        weasel_installed,
        weasel_version,
        weasel_root,
        deployer_path,
        rime_user_dir,
        is_rime_ice_detected,
        active_schema_id,
        active_schema_name,
        patch_files_found,
        total_phrases_count,
        recommended_phrase_file,
        is_double_pinyin,
        available_grammar_models,
    }
}

pub fn scan_grammar_models(user_path: &Path) -> Vec<GrammarModelItem> {
    let mut models = Vec::new();
    if !user_path.exists() {
        return models;
    }

    if let Ok(entries) = std::fs::read_dir(user_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if ext.eq_ignore_ascii_case("gram") {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or_default().to_string();
                            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                            let size_formatted = if size_bytes >= 1024 * 1024 {
                                format!("{:.1} MB", size_bytes as f64 / (1024.0 * 1024.0))
                            } else if size_bytes >= 1024 {
                                format!("{:.1} KB", size_bytes as f64 / 1024.0)
                            } else {
                                format!("{} B", size_bytes)
                            };

                            models.push(GrammarModelItem {
                                name: stem.to_string(),
                                filename,
                                size_bytes,
                                size_formatted,
                            });
                        }
                    }
                }
            }
        }
    }

    // 排序：万象模型排前面，随后按名称字母排序
    models.sort_by(|a, b| {
        let a_wx = a.name.contains("wanxiang");
        let b_wx = b.name.contains("wanxiang");
        match (a_wx, b_wx) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.cmp(&b.name),
        }
    });

    models
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SystemAppItem {
    pub name: String,
    pub display_name: String,
    pub is_running: bool,
    pub window_title: String,
    pub is_webview2: bool,
}

#[cfg(target_os = "windows")]
mod win_gui {
    use core::ffi::c_void;
    use std::collections::HashMap;
    use std::path::Path;

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(
            lp_enum_func: unsafe extern "system" fn(*mut c_void, isize) -> i32,
            lparam: isize,
        ) -> i32;
        fn EnumChildWindows(
            hwnd_parent: *mut c_void,
            lp_enum_func: unsafe extern "system" fn(*mut c_void, isize) -> i32,
            lparam: isize,
        ) -> i32;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
        fn GetWindowTextLengthW(hwnd: *mut c_void) -> i32;
        fn GetWindowTextW(hwnd: *mut c_void, lp_string: *mut u16, n_max_count: i32) -> i32;
        fn GetWindowRect(hwnd: *mut c_void, lp_rect: *mut Rect) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(
            dw_desired_access: u32,
            b_inherit_handle: i32,
            dw_process_id: u32,
        ) -> *mut c_void;
        fn QueryFullProcessImageNameW(
            h_process: *mut c_void,
            dw_flags: u32,
            lp_exe_name: *mut u16,
            lpdw_size: *mut u32,
        ) -> i32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    fn get_exe_path_for_pid(pid: u32) -> Option<String> {
        if pid == 0 {
            return None;
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut buf = [0u16; 512];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(handle);
            if ok == 0 || size == 0 {
                return None;
            }
            Some(String::from_utf16_lossy(&buf[..size as usize]))
        }
    }

    fn exe_name_from_path(full_path: &str) -> Option<String> {
        Path::new(full_path)
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    }

    fn get_window_title(hwnd: *mut c_void) -> String {
        unsafe {
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if copied <= 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..copied as usize]).trim().to_string()
        }
    }

    struct ChildScanCtx {
        host_pid: u32,
        real_exe_path: Option<String>,
        has_webview2_child: bool,
    }

    unsafe extern "system" fn enum_child_proc(hwnd: *mut c_void, lparam: isize) -> i32 {
        let ctx = &mut *(lparam as *mut ChildScanCtx);
        let mut child_pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut child_pid);
        if child_pid != 0 && child_pid != ctx.host_pid {
            if let Some(exe_path) = get_exe_path_for_pid(child_pid) {
                if let Some(exe) = exe_name_from_path(&exe_path) {
                    if exe.eq_ignore_ascii_case("msedgewebview2.exe") {
                        ctx.has_webview2_child = true;
                        return 0;
                    }
                    if !exe.eq_ignore_ascii_case("ApplicationFrameHost.exe") && ctx.real_exe_path.is_none() {
                        ctx.real_exe_path = Some(exe_path);
                    }
                }
            }
        }
        1
    }

    struct EnumGuiCtx {
        // exe_lower -> (exe_name, window_title, is_webview2)
        found: HashMap<String, (String, String, bool)>,
    }

    unsafe extern "system" fn enum_window_proc(hwnd: *mut c_void, lparam: isize) -> i32 {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let title = get_window_title(hwnd);
        if title.is_empty() {
            return 1;
        }
        let mut rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0
            || (rect.right - rect.left) <= 0
            || (rect.bottom - rect.top) <= 0
        {
            return 1;
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if let Some(mut full_path) = get_exe_path_for_pid(pid) {
            let mut exe_name = match exe_name_from_path(&full_path) {
                Some(n) => n,
                None => return 1,
            };

            let mut child_ctx = ChildScanCtx {
                host_pid: pid,
                real_exe_path: None,
                has_webview2_child: false,
            };
            EnumChildWindows(
                hwnd,
                enum_child_proc,
                &mut child_ctx as *mut ChildScanCtx as isize,
            );

            // 若窗口由 UWP 宿主托管，则穿透查找真实的子进程名
            if exe_name.eq_ignore_ascii_case("ApplicationFrameHost.exe") {
                if let Some(real_path) = child_ctx.real_exe_path {
                    if let Some(real_name) = exe_name_from_path(&real_path) {
                        full_path = real_path;
                        exe_name = real_name;
                    } else {
                        return 1;
                    }
                } else {
                    return 1;
                }
            }

            let has_wv2_dll = Path::new(&full_path)
                .parent()
                .map(|dir| dir.join("WebView2Loader.dll").exists())
                .unwrap_or(false);
            let is_webview2 = child_ctx.has_webview2_child || has_wv2_dll;

            let exe_lower = exe_name.to_lowercase();
            let ctx = &mut *(lparam as *mut EnumGuiCtx);
            let entry = ctx.found.entry(exe_lower).or_insert((exe_name, title, is_webview2));
            if is_webview2 {
                entry.2 = true;
            }
        }
        1
    }

    pub fn scan_visible_gui_apps() -> HashMap<String, (String, String, bool)> {
        let mut ctx = EnumGuiCtx {
            found: HashMap::new(),
        };
        unsafe {
            EnumWindows(
                enum_window_proc,
                &mut ctx as *mut EnumGuiCtx as isize,
            );
        }
        ctx.found
    }
}

pub fn detect_system_applications() -> Vec<SystemAppItem> {
    let mut results: Vec<SystemAppItem> = Vec::new();
    let mut seen_names = std::collections::HashSet::new();

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        // 1. 直接通过 Win32 EnumWindows 实时探测当前拥有可见窗口的真实 GUI 软件
        let visible_gui_apps = win_gui::scan_visible_gui_apps();

        // 2. 辅助扫描 running_processes，用于识别已最小化到托盘但仍在后台运行的常见桌面软件
        let mut running_processes = std::collections::HashSet::new();
        let mut cmd = std::process::Command::new("tasklist");
        cmd.args(["/FI", "STATUS eq RUNNING", "/FO", "CSV", "/NH"]);
        cmd.creation_flags(CREATE_NO_WINDOW);

        if let Ok(output) = cmd.output() {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                for line in stdout.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let tokens: Vec<String> = trimmed
                        .split("\",\"")
                        .map(|t| t.trim_matches('"').trim().to_string())
                        .collect();
                    if let Some(exe) = tokens.first() {
                        if !exe.is_empty() && exe.to_lowercase().ends_with(".exe") {
                            running_processes.insert(exe.to_lowercase());
                        }
                    }
                }
            }
        }

        let well_known_windows_apps: [(&str, &str); 46] = [
            ("windowsterminal.exe", "Windows 终端 (Terminal)"),
            ("cmd.exe", "命令提示符 (CMD)"),
            ("powershell.exe", "PowerShell 终端"),
            ("pwsh.exe", "PowerShell Core"),
            ("code.exe", "Visual Studio Code"),
            ("cursor.exe", "Cursor AI 编辑器"),
            ("zed.exe", "Zed 编辑器"),
            ("chrome.exe", "Google Chrome"),
            ("msedge.exe", "Microsoft Edge"),
            ("firefox.exe", "Mozilla Firefox"),
            ("notepad.exe", "Windows 记事本"),
            ("notepad++.exe", "Notepad++"),
            ("wechat.exe", "微信 (WeChat)"),
            ("wechatappex.exe", "微信小程序 (WeChat AppEx)"),
            ("qq.exe", "腾讯 QQ"),
            ("feishu.exe", "飞书 (Lark)"),
            ("dingtalk.exe", "钉钉 (DingTalk)"),
            ("obsidian.exe", "Obsidian 笔记"),
            ("typora.exe", "Typora Markdown"),
            ("idea64.exe", "IntelliJ IDEA"),
            ("pycharm64.exe", "PyCharm"),
            ("webstorm64.exe", "WebStorm"),
            ("goland64.exe", "GoLand"),
            ("clion64.exe", "CLion"),
            ("rider64.exe", "Rider"),
            ("devenv.exe", "Visual Studio IDE"),
            ("sublime_text.exe", "Sublime Text"),
            ("nvim-qt.exe", "Neovim GUI"),
            ("alacritty.exe", "Alacritty 终端"),
            ("wezterm-gui.exe", "WezTerm 终端"),
            ("tabby.exe", "Tabby 终端"),
            ("gitkraken.exe", "GitKraken"),
            ("sourcetree.exe", "SourceTree"),
            ("navicat.exe", "Navicat 数据库"),
            ("dbeaver.exe", "DBeaver 数据库"),
            ("postman.exe", "Postman API"),
            ("apifox.exe", "Apifox"),
            ("potplayer64.exe", "PotPlayer 播放器"),
            ("telegram.exe", "Telegram 聊天"),
            ("wps.exe", "WPS Office"),
            ("winword.exe", "Microsoft Word"),
            ("excel.exe", "Microsoft Excel"),
            ("powerpnt.exe", "Microsoft PowerPoint"),
            ("steam.exe", "Steam 客户端"),
            ("qqmusic.exe", "QQ 音乐"),
            ("cloudmusic.exe", "网易云音乐"),
        ];

        let well_known_map: std::collections::HashMap<&str, &str> =
            well_known_windows_apps.iter().copied().collect();

        // 过滤 Windows 系统桌面壳层、输入法宿主自身、安全宿主等干扰窗口
        let gui_ignore_set: std::collections::HashSet<&str> = [
            "explorer.exe",
            "textinputhost.exe",
            "searchhost.exe",
            "shellexperiencehost.exe",
            "startmenuexperiencehost.exe",
            "lockapp.exe",
            "systemsettings.exe",
            "applicationframehost.exe",
            "dwm.exe",
            "ctfmon.exe",
            "tabtip.exe",
            "widgetboard.exe",
            "crossdeviceresume.exe",
            "nvidia overlay.exe",
            "weaseltune.exe",
            "weaselserver.exe",
            "weaseldeployer.exe",
            "weaselsetup.exe",
        ]
        .iter()
        .cloned()
        .collect();

        // A. 优先放入由 Win32 EnumWindows 实时捕获的真实可见桌面 GUI 应用
        for (exe_lower, (orig_name, win_title, is_webview2)) in visible_gui_apps {
            if gui_ignore_set.contains(exe_lower.as_str()) {
                continue;
            }
            seen_names.insert(exe_lower.clone());
            let display = if let Some(label) = well_known_map.get(exe_lower.as_str()) {
                label.to_string()
            } else {
                orig_name.trim_end_matches(".exe").trim_end_matches(".EXE").to_string()
            };
            results.push(SystemAppItem {
                name: orig_name,
                display_name: display,
                is_running: true,
                window_title: win_title,
                is_webview2,
            });
        }

        // B. 补充常见软件清单（既识别后台托盘运行中的应用，也作为输入框联想候选）
        for (exe, label) in &well_known_windows_apps {
            let exe_lower = exe.to_lowercase();
            if seen_names.contains(&exe_lower) {
                continue;
            }
            seen_names.insert(exe_lower.clone());
            let is_running = running_processes.contains(&exe_lower);
            results.push(SystemAppItem {
                name: exe.to_string(),
                display_name: label.to_string(),
                is_running,
                window_title: String::new(),
                is_webview2: false,
            });
        }
    }

    results.sort_by(|a, b| {
        b.is_running
            .cmp(&a.is_running)
            .then_with(|| a.display_name.cmp(&b.display_name))
    });
    results
}

