use serde::{Deserialize, Serialize};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use crate::detector::detect_weasel_paths;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DeployResult {
    pub success: bool,
    pub message: String,
    pub deployer_used: String,
}

// 全局互斥状态，防止并发多次调用 WeaselDeployer 导致死锁或文件争抢
static IS_DEPLOYING: AtomicBool = AtomicBool::new(false);

struct DeployGuard;
impl Drop for DeployGuard {
    fn drop(&mut self) {
        IS_DEPLOYING.store(false, Ordering::SeqCst);
    }
}

/// 执行 WeaselDeployer 命令（支持 /deploy 和 /sync 等参数），带互斥锁与超时保护
pub fn run_weasel_command(
    arg: &str,
    custom_deployer: Option<String>,
    success_msg: &str,
) -> DeployResult {
    // 1. 尝试获取互斥锁。如果已有部署任务正在进行，直接返回提示，避免重复执行争抢锁
    if IS_DEPLOYING
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return DeployResult {
            success: false,
            message: "小狼毫部署程序正在后台执行中，请耐心等待完成，请勿频繁重复点击！".to_string(),
            deployer_used: String::new(),
        };
    }

    let _guard = DeployGuard;

    let deployer_path = if let Some(p) = custom_deployer {
        if !p.trim().is_empty() && std::path::Path::new(&p).exists() {
            p
        } else {
            let (_, _, detected) = detect_weasel_paths();
            detected.unwrap_or_default()
        }
    } else {
        let (_, _, detected) = detect_weasel_paths();
        detected.unwrap_or_default()
    };

    if deployer_path.is_empty() || !std::path::Path::new(&deployer_path).exists() {
        return DeployResult {
            success: false,
            message: "未找到 WeaselDeployer.exe 部署程序，请检查小狼毫安装路径".to_string(),
            deployer_used: String::new(),
        };
    }

    // 2. 构造并启动子进程，设置 Windows CREATE_NO_WINDOW 标志避免控制台弹窗与标准流挂起
    let mut cmd = Command::new(&deployer_path);
    if let Some(parent) = std::path::Path::new(&deployer_path).parent() {
        cmd.current_dir(parent);
    }
    cmd.arg(arg);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return DeployResult {
                success: false,
                message: format!("无法启动部署程序进程: {}", e),
                deployer_used: deployer_path,
            };
        }
    };

    // 3. 超时循环等待（小狼毫部署可能需重新编译词库，设置 45 秒超时上限），绝不永久阻塞主线程
    let start = Instant::now();
    let timeout = Duration::from_secs(45);
    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    return DeployResult {
                        success: false,
                        message: "小狼毫部署超时（已等待超过 45 秒）。可能因输入法文件被某些程序独占占用，已自动停止等待。".to_string(),
                        deployer_used: deployer_path,
                    };
                }
                std::thread::sleep(Duration::from_millis(150));
            }
            Err(e) => {
                return DeployResult {
                    success: false,
                    message: format!("等待部署进程退出时出错: {}", e),
                    deployer_used: deployer_path,
                };
            }
        }
    };

    if exit_status.success() {
        // 小狼毫重新部署后，WeaselServer 会继续保留已打开应用在部署前创建的 IME 会话，
        // 导致 app_options 中的 ascii_mode（默认英文）对已打开的窗口不生效。
        // 这里按小狼毫官方 stop_service / start_service 规范静默重启 WeaselServer.exe，使全部特定应用规则立即生效。
        if arg == "/deploy" {
            stop_weasel_server();
            start_weasel_server();
        }

        DeployResult {
            success: true,
            message: success_msg.to_string(),
            deployer_used: deployer_path,
        }
    } else {
        DeployResult {
            success: false,
            message: format!("部署程序返回非零退出代码: {}", exit_status),
            deployer_used: deployer_path,
        }
    }
}

pub fn trigger_deploy(custom_deployer: Option<String>) -> DeployResult {
    run_weasel_command(
        "/deploy",
        custom_deployer,
        "重新部署指令已成功发送给小狼毫，配置与词库已刷新！",
    )
}

fn find_weasel_server_exe() -> Option<std::path::PathBuf> {
    let (_, _, detected) = detect_weasel_paths();
    let deployer_path = detected?;
    let parent = std::path::Path::new(&deployer_path).parent()?;
    let server_exe = parent.join("WeaselServer.exe");
    if server_exe.exists() {
        Some(server_exe)
    } else {
        None
    }
}

/// 静默停止 WeaselServer.exe，释放 lunar.db / *.gram 等内存映射文件句柄（避免 Windows os error 1224）
pub fn stop_weasel_server() -> bool {
    let Some(server_exe) = find_weasel_server_exe() else {
        return false;
    };
    let mut quit_cmd = Command::new(&server_exe);
    if let Some(parent) = server_exe.parent() {
        quit_cmd.current_dir(parent);
    }
    quit_cmd.arg("/q");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        quit_cmd.creation_flags(0x08000000);
    }
    if let Ok(mut child) = quit_cmd.spawn() {
        let start = Instant::now();
        let timeout = Duration::from_secs(2);
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) => {
                    if start.elapsed() >= timeout {
                        let _ = child.kill();
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(30));
                }
                Err(_) => break,
            }
        }
    }
    std::thread::sleep(Duration::from_millis(350));
    true
}

/// 静默独立拉起 WeaselServer.exe 服务
pub fn start_weasel_server() {
    let Some(server_exe) = find_weasel_server_exe() else {
        return;
    };
    let mut start_cmd = Command::new(&server_exe);
    if let Some(parent) = server_exe.parent() {
        start_cmd.current_dir(parent);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NO_WINDOW
        start_cmd.creation_flags(0x08000008);
    }
    let _ = start_cmd.spawn();
}

/// RAII 守卫：确保即使解压/写入中途提前返回 Err，WeaselServer.exe 也会被自动拉起
pub struct WeaselServerResumeGuard {
    active: bool,
}

impl WeaselServerResumeGuard {
    pub fn new(paused: bool) -> Self {
        Self { active: paused }
    }

    pub fn disarm(&mut self) {
        self.active = false;
    }
}

impl Drop for WeaselServerResumeGuard {
    fn drop(&mut self) {
        if self.active {
            start_weasel_server();
        }
    }
}
