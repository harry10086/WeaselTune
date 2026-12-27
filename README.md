# WeaselTune (小狼毫输入法配置中心)
WeaselTune 是一款专为 **小狼毫（Weasel）输入法** 量身定制的现代图形化配置与管理工具。

> [!Tip]
> 万象拼音方案自定义的东西实在太多，而且和其他拼音方案相差太大，导致各种问题层出不穷，烧了很多的 token 还不能完全解决.
> 
> 所以我放弃了，如果万象拼音配置还有问题，希望大家用 AI 自己解决吧，如果有可能，可以提交 PR 给我来合并。
>
> 反正我是没想通，万象拼音并不比其他方案优秀很多，却搞了很多乱七八糟的，比如 / 换双拼部署这种，不是脱裤子放屁吗？累了，不搞他了。
> 
> 我一直是用小狼毫，用雾凇拼音，WeaselTune 会一直更新。


基于 **Tauri 2.x + Rust + React + TypeScript** 构建，具备极小体积、极速启动、原生底层支持与高保真现代化视觉体验。
![dashboard](https://github.mianao.info/https://raw.githubusercontent.com/harry10086/picx-images-hosting/master/Rime/dashboard.webp)
---

## 🌟 核心特性

1. **Rime 原生补丁体系安全同步（Zero Destruction）**：
   - 遵循 Rime 原生机制，绝不直接篡改或覆盖底层原始 YAML 文件。
   - 所有定制化修改一律结构化写入 `%APPDATA%\Rime\*.custom.yaml` 的 `patch:` 节点。
   - 无论日后如何拉取或更新雾凇拼音最新词库与脚本，您的个人定制配置绝不丢失。

2. **开源拼音方案下载与更新中心（Schema Store & Clean Switch）**：
   - 内置 5 大主流开源拼音方案与语法模型一键安装与更新：**雾凇拼音 Harry 修改版**（中英日互译 + Markdown 词典）、**雾凇拼音官方原版**、**万象拼音**（支持 **Base / Lite / Pure / Pro** 全系列及 9 种 Pro 辅助码可选）、**万象语言模型 (LTS)**（`wanxiang-lts-zh-hans.gram`）、**薄荷拼音**与**白霜拼音**。
   - 支持一键检查 GitHub 最新版本/提交、实时下载解压进度条、**GitHub 镜像加速切换**（直连 / `ghfast.top` / `gh-proxy.com` / 自定义前缀）以及雾凇 Harry 版与原版内容指纹精准互斥识别。
   - 精确追踪每个方案释放的文件清单，支持 **一键卸载方案** 与 **「干净切换」模式**（安装新方案前自动清理旧方案文件，同时严密保护 `*.custom.yaml`、`custom_phrase.txt`、`*.userdb/` 及共享语言模型）。

3. **多方案深度适配与候选词排序调频控制**：
   - 深度拆解 [雾凇拼音 rime-ice](https://github.com/harry10086/rime-ice)（含全拼与 7 大双拼变体），全面适配 [万象拼音](https://github.com/amzxyz/rime-wanxiang)、[薄荷输入法](https://github.com/Mintimate/oh-my-rime) 与 [白霜拼音](https://github.com/gaboolic/rime-frost)。
   - **候选词排序与调频管理面板**：可视化管理特定编码置顶/调序（`pin_cand_filter`）、动态自动调频开关（`translator/enable_user_dict`）、长词优先（`long_word_filter`）及降低英文候选排位（`reduce_english_filter` 三档模式）。
   - **Octagram 上下文语言模型调优**：自动扫描本地 `*.gram` 语法模型，内置万象官方推荐科学配方参数并支持自由微调。
   - 提供完整全拼模糊音规则开关（自动防御非全拼方案键位污染）、中英日词典释义滤镜（支持中译英/中译日互斥切换及英译中）、Emoji 候选、简繁切换、部件拆字（`radical_pinyin`）、英文混输补全（`melt_eng`）及 Markdown 成对符号居中。

4. **无损外挂自定义词典与扩展词库（Lossless Custom Dictionaries）**：
   - 支持一键导入外部 `.dict.yaml`、`txt` 文本词库，或一键新建自定义空词库。
   - 采用标准 Rime 扩展挂载架构：自动在用户目录维护 `rime_ice.extended.dict.yaml` 并通过补丁挂载，**完全不改动原版 `rime_ice.dict.yaml`**。
   - 上游更新雾凇拼音源码或重新拉取词库时，个人专业词库永不冲突、永不丢失。
   - 支持在界面中直观开关挂载状态、调出系统默认编辑器直接编辑词条、或在资源管理器中一键高亮定位。

5. **实时候选框所见即所得模拟渲染与皮肤方案定制**：
   - 内置小狼毫真实候选框渲染模拟引擎与实时打字测试框，实时预览横排/竖排布局、预编辑拼音光标、皮肤配色、Win11 强调色条（`hilited_mark_color`）、候选字号、圆角与边框。
   - 精选收录雾凇拼音、Win11 浅/暗色与小狼毫经典高颜值皮肤（纯粹 Purity、远山雪 Nord、微信键盘风等），支持一键「恢复默认颜色」与一键「导出皮肤 YAML」。
   - **新建、导入与可视化删除自定义皮肤**：
     - 支持直接粘贴 Rime Weasel 皮肤 YAML 代码（兼容 `argb`、`rgba`、`abgr` 及各类 16 进制颜色格式）或手动调色创建，自动无损写入 `weasel.custom.yaml`；
     - 支持在界面中直接管理并删除用户新建/导入的自定义皮肤（带二次确认，自动保护官方内置皮肤），无需再手动修改配置文件。

6. **自定义短语与快捷输入（智能适配双拼 `custom_phrase_double.txt`）**：
   - 可视化表格管理 `%APPDATA%\Rime\custom_phrase.txt` 与双拼专用 `%APPDATA%\Rime\custom_phrase_double.txt`。
   - **智能识别双拼方案**：根据当前主方案（小鹤双拼、自然码、微软双拼等）自动匹配并加载双拼短语文件，避免双拼两键编码冲突；
   - 支持全拼/双拼双轨短语随时切换查看，自动提示当前方案生效状态并展示词条数统计；
   - 支持快捷录入手机号、常用邮箱、模板文字，支持快速增删改查、外部编辑器调用及导出备份。

7. **特定应用专属行为（`app_options`）与按键习惯定制**：
   - **原生 Win32 实时 GUI 应用智能探测**：自动枚举运行中的桌面窗口软件与托盘程序，点击即填入并自动识别 WebView2 内核应用给予明确提示；支持针对终端、编辑器、浏览器等独立配置默认英文模式或行内预编辑，部署后自动刷新小狼毫服务端缓存即时生效。
   - **灵活的按键与切换习惯**：支持翻页按键、Shift / Caps Lock 切换行为精细配置，方案选单快捷键（`switcher/hotkeys`）支持全部清空不设置以避免热键冲突。

8. **本地离线打字统计与活跃热力图看板**：
   - 轻量本地记录上屏字数，完全离线、绝不联网且不记录任何输入文本内容；提供今日 / 近 30 天打字趋势与活跃热力图统计。

9. **用户词典同步（Rime Sync）与跨设备同步管理**：
   - 可视化配置 `%APPDATA%\Rime\installation.yaml` 中的设备识别代号（`installation_id`）与全局同步目录（`sync_dir`，支持网盘与坚果云）。
   - 支持选择同步文件夹、一键打开同步目标目录，以及直接调用 `WeaselDeployer.exe /sync` 触发静默同步。

10. **自动时间戳备份、Diff 比对与一键安全回滚**：
    - 每次保存写入补丁或安装/卸载方案前自动生成时间戳备份快照。
    - 内置 Diff 差异查看器，清楚展示修改内容，支持一键还原至任意历史版本。

11. **静默自动重新部署与防卡死保护（Silent Deploy & Anti-Freeze）**：
    - 自动探测注册表与小狼毫安装路径（支持 0.16.x 与 0.17.x）。
    - **全局进程互斥与超时保护**：内置全局原子锁与 45 秒超时机制，杜绝多次快速点击导致小狼毫部署程序（`WeaselDeployer.exe`）争抢文件锁引发的无响应与死锁；
    - **全局部署加载遮罩**：保存并部署时自动显示全屏防重入遮罩并互斥锁定所有操作按钮，彻底消除高频点击导致的 Windows 未响应（Ghost Window）判定与白屏强制结束；
    - 注入 Windows `CREATE_NO_WINDOW` 标志，部署过程无控制台闪烁。

---

## 🛠️ 开发与构建指南 (Development Guide)

### 1. 前置环境要求 (Prerequisites)

在开始克隆和运行本项目前，请确保您的开发环境中已安装以下核心工具：

- **Node.js**：
  - 推荐版本：`v20.x` LTS 以上（自带 npm 包管理器）。
  - 验证命令：
    ```bash
    node -v
    npm -v
    ```
- **Rust 编译环境 (Rust toolchain)**：
  - Tauri 2.x 底层由 Rust 驱动，需要 Rust 编译器与 Cargo 工具。
  - 安装方法：访问 [Rust 官方安装指南](https://www.rust-lang.org/tools/install) 下载并运行 `rustup-init.exe`。
  - 验证命令：
    ```bash
    rustc --version
    cargo --version
    ```
- **C++ 构建工具 (Microsoft C++ Build Tools)**：
  - Windows 环境下必须具备 MSVC 编译链接器。
  - 安装方法：通过 [Visual Studio Installer](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 安装，并务必勾选 **“使用 C++ 的桌面开发” (Desktop development with C++)**。
- **WebView2 Runtime**：
  - Windows 10/11 通常已默认随系统预装。若精简版系统缺失，请前往微软官网下载安装 Evergreen 独立安装包。

---

### 2. 获取源码与依赖安装 (Setup)

```bash
# 1. 克隆代码仓库至本地
git clone https://github.com/harry10086/WeaselTune.git

# 2. 进入项目主目录
cd WeaselTune

# 3. 安装前端模块依赖 (React 19 / TypeScript / Vite / Lucide-react 等)
npm install
```

> 💡 **说明**：Rust 后端核心依赖（Tauri 2.x、Serde、serde_yaml、chrono、winreg 等）已在 `src-tauri/Cargo.toml` 中配置好。在首次运行开发或打包指令时，Cargo 会自动下载并编译所有依赖库，**无需手动安装**。

---

### 3. 本地开发与实时热更新 (Development)

```bash
# 一键启动全栈桌面开发模式（前端 Vite + 后端 Tauri）
npm run tauri dev
```

- **开发特性说明**：
  - **前端热重载 (HMR)**：修改 `src/` 下的任意 React 组件、TS 逻辑或 CSS 样式后，桌面窗口毫秒级实时刷新，无需重启应用。
  - **后端自动重编译**：修改 `src-tauri/src/` 下的 Rust 代码时，Tauri 会自动重新编译底层二进制并重载窗口。
  - **开发者工具 (DevTools)**：在应用窗口中按下 `F12` 键即可呼出 Chromium 开发者调试控制台，查看网络请求、控制台日志与 DOM 结构。

---

### 4. 生产构建与打包发布 (Build & Release)

项目支持两种打包分发形式，按需选择：

#### 方案 A：纯绿色便携单文件版 (Portable EXE) — 推荐日常使用
适合无需安装直接运行、放入 U 盘随身携带或直接分享：
```bash
npm run build:portable
```
- **输出文件**：`src-tauri/target/release/WeaselTune.exe`
- **体积优势**：体积仅约 **4.6 MB**，双击秒开，原生无冗余，不在系统留下残留。

#### 方案 B：完整向导安装包 (NSIS Setup / MSI)
适合需要桌面快捷方式、开始菜单图标与控制面板标准卸载支持的用户：
```bash
# 制作 Windows 安装包（NSIS / MSI）
npm run build:installer
# 或运行标准构建
npm run tauri build
```
- **输出文件**：`src-tauri/target/release/bundle/nsis/WeaselTune_0.1.0_x64-setup.exe`

---

### 5. 常见构建与调试问题排查 (FAQ)

- **Q1: PowerShell 提示“无法加载脚本，因为在此系统上禁止运行脚本” (`PSSecurityException`)**
  - **原因**：Windows PowerShell 默认的脚本执行策略限制。
  - **解决**：在终端中执行以下命令放行当前用户脚本权限：
    ```powershell
    Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
    ```
    或者直接在传统的 CMD 命令提示符中执行 `npm run ...`。

- **Q2: Cargo 编译报错 `error: linker link.exe not found`**
  - **原因**：开发机未安装 Microsoft C++ 构建工具或未配置环境变量。
  - **解决**：打开 Visual Studio Installer，安装“使用 C++ 的桌面开发”工作负载并重启终端。

- **Q3: 提示 `Blocking waiting for file lock on build directory`**
  - **原因**：上一次运行的 dev 调试进程未完全退出，占用了 target 目录文件锁。
  - **解决**：在任务管理器中关闭残留的 `WeaselTune.exe` 进程，或在终端按下 `Ctrl + C` 退出后再重新运行。

---

## 📂 项目结构
```
WeaselTune/
├── src-tauri/               # Rust 后端核心
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── detector.rs      # Windows 注册表与小狼毫环境探测
│       ├── patcher.rs       # 安全的 Rime custom.yaml 补丁读写引擎
│       ├── deployer.rs      # WeaselDeployer.exe 静默部署调用
│       ├── backup.rs        # 时间戳备份、差异对比与回滚
│       ├── phrases.rs       # custom_phrase.txt 表格化解析与序列化
│       ├── sync.rs          # Rime 用户词典跨设备同步管理
│       ├── schema_store.rs  # 开源拼音方案/模型下载、安全解压、更新检查与卸载
│       └── lib.rs           # Tauri IPC 命令注册与全链路集成测试
├── CHANGELOG.md             # 完整版本更新日志（自动驱动 GitHub Release 说明）
├── extras/                  # 扩展脚本 (如 input_stats.lua 打字统计采集器)
├── docs/                    # 补充功能与已知限制说明文档
└── src/                     # React 前端现代 UI
    ├── components/
    │   ├── CandidatePreview.tsx     # 实时候选框高保真预览
    │   ├── DashboardView.tsx        # 仪表盘与环境诊断
    │   ├── SchemaStoreView.tsx      # 开源方案下载、更新、卸载与干净切换中心
    │   ├── StatsView.tsx            # 打字统计与打字热力图
    │   ├── AppearanceView.tsx       # 外观、皮肤、横竖排、自定义皮肤管理与删除
    │   ├── RimeIceView.tsx          # 拼音方案开关、词库挂载、模糊音与语言模型
    │   ├── CandidateSortingCard.tsx # 候选词排序、自动调频与编码置顶管理面板
    │   ├── KeysView.tsx             # 翻页按键与中英切换习惯
    │   ├── PhrasesView.tsx          # 自定义短语可视化表格
    │   ├── AppRulesView.tsx         # 特定应用实时探测与专属规则
    │   └── BackupDiffView.tsx       # 备份历史与 Diff 比对回滚
    ├── types.ts             # 强类型定义
    ├── index.css            # 现代深色设计系统
    └── App.tsx              # 应用主体与导航

```
## 📄 开源许可证

本项目基于 [GPL-3.0 许可证](LICENSE) 分发。