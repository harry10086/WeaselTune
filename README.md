# WeaselTune (小狼毫输入法配置中心)
WeaselTune 是一款专为 **小狼毫（Weasel）输入法** 量身定制的现代图形化配置与管理工具。

基于 **Tauri 2.x + Rust + React + TypeScript** 构建，具备极小体积、极速启动、原生底层支持与高保真现代化视觉体验。
![dashboard](https://github.mianao.info/https://raw.githubusercontent.com/harry10086/picx-images-hosting/master/Rime/dashboard.webp)
---

## 🌟 核心特性

1. **Rime 原生补丁体系安全同步（Zero Destruction）**：
   - 遵循 Rime 原生机制，绝不直接篡改或覆盖底层原始 YAML 文件。
   - 所有定制化修改一律结构化写入 `%APPDATA%\Rime\*.custom.yaml` 的 `patch:` 节点。
   - 无论日后如何拉取或更新雾凇拼音最新词库与脚本，您的个人定制配置绝不丢失。

2. **以常见输入方案为基准模板**：
   - 深度拆解 [雾凇拼音 rime-ice](https://github.com/harry10086/rime-ice) Harry 修改的带中英文释义功能的配置源。
   - 支持[万象拼音](https://github.com/amzxyz/rime-wanxiang)，[薄荷输入法](https://github.com/Mintimate/oh-my-rime)，[白霜拼音](https://github.com/gaboolic/rime-frost)定制化配置。
   - 可视化提供平翘舌（z↔zh）、鼻边音（l↔n）、唇齿音（f↔h）、前后鼻音等完整模糊音规则开关。
   - 完整支持 Lua 词典释义滤镜（中英双向释义、最大释义项数、最大字符限制）。
   - 包含 Emoji 候选、简繁切换、部件拆字（radical_pinyin）、英文混输补全（melt_eng）及 Markdown 成对符号居中。

3. **无损外挂自定义词典与扩展词库（Lossless Custom Dictionaries）**：
   - 支持一键导入外部 `.dict.yaml`、`txt` 文本词库，或一键新建自定义空词库。
   - 采用标准 Rime 扩展挂载架构：自动在用户目录维护 `rime_ice.extended.dict.yaml` 并通过补丁挂载，**完全不改动原版 `rime_ice.dict.yaml`**。
   - 上游更新雾凇拼音源码或重新拉取词库时，个人专业词库永不冲突、永不丢失。
   - 支持在界面中直观开关挂载状态、调出系统默认编辑器直接编辑词条、或在资源管理器中一键高亮定位。

4. **实时候选框所见即所得模拟渲染与皮肤方案定制**：
   - 内置小狼毫真实候选框渲染模拟引擎。
   - 实时预览横排/竖排布局、预编辑拼音光标、皮肤配色、候选字号、圆角与边框。
   - 精选收录雾凇拼音与小狼毫经典高颜值皮肤（纯粹 Purity、远山雪 Nord、微信键盘风等），支持一键“恢复默认颜色”。
   - **新建与直接复制导入皮肤方案**：
     - 支持直接粘贴 Rime Weasel 皮肤 YAML 代码（兼容 `argb`、`rgba`、`abgr` 及各类 16 进制颜色格式），内置严谨语法校验；
     - 自动为缺失项补齐黑白默认值，无需繁琐补全每个颜色字段；
     - 支持可视化手动创建与调色，并实时预览候选框渲染效果，修改后自动无损写入 `weasel.custom.yaml` 并持久生效。

5. **自定义短语与快捷输入（智能适配双拼 `custom_phrase_double.txt`）**：
   - 可视化表格管理 `%APPDATA%\Rime\custom_phrase.txt` 与双拼专用 `%APPDATA%\Rime\custom_phrase_double.txt`。
   - **智能识别双拼方案**：根据当前主方案（小鹤双拼、自然码、微软双拼等）自动匹配并加载双拼短语文件，避免双拼两键编码冲突；
   - 支持全拼/双拼双轨短语随时切换查看，自动提示当前方案生效状态并展示词条数统计；
   - 支持快捷录入手机号、常用邮箱、模板文字，支持快速增删改查、外部编辑器调用及导出备份。

6. **特定应用专属行为（app_options）**：
   - 针对终端（Windows Terminal, CMD, PowerShell）、代码编辑器（VS Code）、浏览器等独立设置启动时默认英文模式或行内预编辑。

7. **用户词典同步（Rime Sync）与跨设备同步管理**：
   - 可视化配置 `%APPDATA%\Rime\installation.yaml` 中的设备识别代号（`installation_id`）与全局同步目录（`sync_dir`，支持网盘与坚果云）。
   - 支持选择同步文件夹、一键打开同步目标目录，以及直接调用 `WeaselDeployer.exe /sync` 触发静默同步。

8. **自动时间戳备份、Diff 比对与一键安全回滚**：
   - 每次保存写入补丁前自动生成时间戳备份。
   - 内置 Diff 差异查看器，清楚展示修改内容。
   - 支持一键还原至任意历史版本。

9. **静默自动重新部署与防卡死保护（Silent Deploy & Anti-Freeze）**：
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
│       └── lib.rs           # Tauri IPC 命令注册与全链路集成测试
├── extras/                  # 扩展脚本 (如 input_stats.lua 打字统计采集器)
├── docs/                    # 补充功能与已知限制说明文档
└── src/                     # React 前端现代 UI
    ├── components/
    │   ├── CandidatePreview.tsx # 实时候选框高保真预览
    │   ├── DashboardView.tsx    # 仪表盘与环境诊断
    │   ├── StatsView.tsx        # 打字统计与打字热力图
    │   ├── AppearanceView.tsx   # 外观、皮肤、横竖排与圆角
    │   ├── RimeIceView.tsx      # 雾凇拼音功能开关与模糊音
    │   ├── KeysView.tsx         # 翻页按键与中英切换习惯
    │   ├── PhrasesView.tsx      # 自定义短语可视化表格
    │   ├── AppRulesView.tsx     # 特定应用英文模式规则
    │   └── BackupDiffView.tsx   # 备份历史与 Diff 比对回滚
    ├── types.ts             # 强类型定义
    ├── index.css            # 现代深色设计系统
    └── App.tsx              # 应用主体与导航

```
## 📦 更新
### v0.2.7 版本更新摘要
 * 🖥️ **特定应用专属规则（`app_options`）实时 GUI 智能探测与体验革新**：
   - **原生 Win32 实时探测运行中桌面 GUI 软件**：直接枚举当前桌面真实可见窗口进程并穿透识别 UWP 子进程，结合后台进程辅助识别托盘应用，自动过滤系统外壳与小狼毫自身进程，免去用户手动查找 `.exe` 进程名的繁琐操作；
   - **点击即输入与自动刷新**：顶部绿色胶囊实时呈现运行中软件，窗口重获焦点时自动刷新（亦支持手动「刷新探测」），点击任意应用名即可直接填入输入框并触发联想与 `.exe` 后缀自动补全；
   - **WebView2 应用智能识别与机制提示**：自动探测基于微软 Edge WebView2 内核的软件并标注 `WebView2` 徽章，点击时明确提示输入焦点实际宿主的限制及 `msedgewebview2.exe` 一键切换选项；
   - **彻底修复行内预编辑误覆写与部署即时生效**：读取未单独配置 `inline_preedit` 的应用时默认继承全局行内预编辑设置，界面改为语义清晰的「行内跟随光标 / 候选框内顶部显示」选择并移除易误触的反转开关；同时在部署成功后自动静默重启 `WeaselServer.exe` 刷新会话缓存，让规则对已打开窗口立即可用。
 * ⌨️ **方案选单切换快捷键（`switcher/hotkeys`）支持「一个都不设置」**：
   - 解除前后端在快捷键列表为空时强制回退默认快捷键的限制，支持取消勾选全部预设、逐个移除或一键「清空全部（不设置）」；
   - 后端向 `default.custom.yaml` 规范写入 `"switcher/hotkeys": []` 并在重载时完整保留空列表状态，彻底避免方案选单热键与日常软件快捷键冲突。
 * 📌 **新增「候选词排序与调频控制」管理面板**：
   - **特定编码置顶 / 排序管理（`pin_cand_filter`）**：自动读取并可视化编辑各编码置顶候选规则，支持新增/修改/删除、整条规则上下调序，以及直接点击词条 `←` / `→` 调整候选优先顺序与一键恢复雾凇默认置顶；清空列表时显式写入 `"pin_cand_filter": []` 以防回退继承默认置顶；
   - **动态自动调频开关（`translator/enable_user_dict`）**：支持全方案一键开关动态调频，按需锁定词典固定词序；
   - **长词优先与降低英文排位控制**：支持雾凇全拼 `long_word_filter` 安全开关（通过 `idx: 9999` 跳过而不破坏其它滤镜顺序）及雾凇全拼/双拼 `reduce_english_filter/mode`（`custom` 智能降权 / `all` 全部降权 / `none` 关闭降权）三档调节。

### v0.2.6 版本更新摘要
 * 🚀 **新增「设为默认方案」一键置顶功能**：
   - 输入方案选单中的已启用备选方案新增「设为默认方案」快捷按钮，无需反复按箭头逐级上移，一键即可将目标方案置顶为第一首选默认输入方案。
 * 🔤 **全面打通雾凇官方双拼方案族（小鹤/微软/自然码等 7 大双拼）**：
   - 彻底修复切换到雾凇双拼方案（`double_pinyin_flypy`、`double_pinyin_mspy` 等）时，「单字/词组输入」、「部件拆字反查」、「英文混输补全」、「英文派生规则」及「中英双向词典释义滤镜」6 个专属开关在界面消失的问题；
   - 后端补丁保存自动为当前启用的雾凇双拼方案同步生成完整的专属配置补丁（`{schema_id}.custom.yaml`），与全拼主方案享有完全一致的词典释义与增强功能。
 * 🛡️ **全局非全拼方案模糊音防御体系（防键位污染）**：
   - 彻底阻断全拼模糊音正则规则（如 `derive/^([zcs])h/$1/`）注入到双拼（雾凇双拼、薄荷双拼、白霜双拼）、九键（白霜T9、万象T9）、五笔及形码方案的配置文件中，保护专用按键映射不受污染；
   - 前端模糊音面板自适应识别非全拼方案并展示友好说明卡片，指引在全拼方案中体验模糊音。
 * 🐘 **万象拼音单字优先与字符集过滤全打通**：
   - 为万象拼音开放「单字 / 词组输入」开关（对接万象原生 `char_priority`），并新增「字符集过滤 (charset_filter)」专属开关卡片（8105 通用规范汉字 / 全字表大字集自由切换，支持 Ctrl+G 实时联动）；
   - 后端补丁保存完整写入 `char_priority` 与 `charset_filter` 状态重置。
 * 🧠 **万象语言模型官方科学配方全面对齐与自动调优**：
   - 自动识别万象语法模型（如 `wanxiang-lts-zh-hans`），默认搭配长度精准对齐官方推荐的最佳实践：搭配最小长度设为 `3`（三元搭配模型触发，彻底避免二元高频词提前截断破坏整句语境），搭配最大长度设为 `6`；
   - 自动注入完整的科学惩罚权重矩阵（`collocation_penalty: -14`、`non_collocation_penalty: -6`、`weak_collocation_penalty: -100`、`rear_penalty: -20`、`translator/contextual_suggestions: false`、`translator/max_homophones: 8`），开箱即拥有官方演示级的自然长句联想效果；
   - 模型关闭时支持全量配置对称清理（`~`），保持 YAML 补丁规范干净；同时确保手动调参滑块保持 100% 优先控制权；
   - Octagram 语言模型卡片全面覆盖雾凇全拼/双拼、白霜全系、薄荷全系与万象全系方案。
 * 🛡️ **修复打字统计在常规保存时被意外冲刷覆盖问题**：
   - 解决打字统计开启后，在其他设置页面（如外观、按键）修改并部署时打字统计被重置为未开启的问题；
   - 实现前后端实时状态联动与后端常规保存防冲刷保护，杜绝统计滤镜被非统计页面的保存操作覆盖。

> 不敢再提全平台支持 RimeTune (中州韵输入法配置中心)：[https://github.com/harry10086/RimeTune](https://github.com/harry10086/RimeTune)，第一 Linux 发行版多，试装了近十个系统，测出问题改都改不过来，说实话我也想不通，不就是改下YAML的事吗，为什么这么难？我看 Linux 还是适合无图形界面的操作环境；第二没钱买 macOS 设备，也就没法测试了。我现在已经放弃了这种不切实际的想法，还是安安心心修好 Windows 的小狼毫吧。

### v0.2.5 版本更新摘要
 * 🐞 **修复皮肤作者等字段特殊引号导致 YAML 语法损坏问题 (Issue #1)**：
   - 底层增加 `yaml_escape_str` 严格转义机制与写入前语法自检，彻底规避双引号等字符破坏小狼毫配置。
 * 📊 **新增「打字统计」模块与活跃热力图看板 (Issue #2)**：
   - 本地轻量安全记录上屏字数，完全离线、绝不上网且不记录任何输入文本；提供今日/近30天打字量趋势与活跃热力图。
 * 🧠 **修复万象拼音/语言模型配置状态保存与识别异常 (Issue #3)**：
   - 解决应用重新加载时语言模型开关与八股文语法状态识别不一致的问题，确保补丁配置准确回显。
 * 🎨 **界面交互与排版视觉体验全面优化**：
   - 优化外观设置中未选中字体的对比度，修复字号单位与行内预编辑折行不美观的问题；
   - 修复方案配置状态徽标（已开启/已关闭）异常竖排折行的问题；
   - 方案特色速查卡片与词库挂载解耦，特色功能支持多行自适应换行并补充 `vhelp` 全量索引指引；
   - 仪表盘用户补丁卡片新增 Rime 用户目录「打开文件夹」一键直达按钮；
   - 侧边栏新增 GitHub 仓库直达图标及「检查版本更新」功能。
### v0.2.4 版本更新摘要
 * 🧠 **万象拼音语言模型完整支持**：
   - **自动扫描与识别**：后端底层自动扫描 `%APPDATA%\Rime` 目录下所有 `*.gram` 语言模型文件（如万象官方 `wanxiang-lts-zh-hans.gram`），自动提取模型标识与文件大小，并在系统仪表盘以专属诊断卡片直观呈现；
   - **零破坏补丁自动挂载**：遵循 Rime 原生规范，开启时结构化写入 `grammar/language`、`grammar/collocation_max_length`、`grammar/collocation_min_length` 及 `translator/contextual_suggestions: false` 补丁，关闭时安全卸载，彻底打通万象方案的长句预测能力；
   - **科学调校搭配长度**：根据万象官方推荐调优基准，将搭配最大长度滑块科学收拢至 `2~8` 范围并明确标注 **`推荐 5~6 词 (万象官方基准)`**，在获得极佳整句命中率的同时彻底规避长句输入卡顿掉帧。
### v0.2.3 版本更新摘要
 * 🐞 **彻底解决 Caps Lock 锁定后触发输入法及退格卡死 Bug (Issue #2)**：
   - **补全 Rime 切换键定义**：修复了在生成 `default.custom.yaml` 的 `ascii_composer/switch_key` 块时缺失 `Caps_Lock` 定义的缺陷，防止整块字典覆盖导致小狼毫 Caps Lock 绑定置空；
   - **打通经典大写锁定与动作控制**：后端与界面全面打通 `Caps_Lock`（默认 `clear`）与 `good_old_caps_lock` 开关，确保开启大写锁定时清空未完成拼音并直通西文，彻底杜绝状态异常与退格乱删卡死；
   - **交互界面可配置**：在「快捷按键」模块增加 Caps Lock 切换行为下拉选择框，并提供防坑说明。
 * 🌐 **彻底修复同步备份目录中文乱码问题 (Issue #2)**：
   - **消除 PowerShell 默认编码污染**：重构底层目录选择器与词库导入文件选择器的跨进程通信管道，将路径在 PowerShell 内部编码为 UTF-8 十六进制字节后再传递给 Rust 安全解码；
   - **全球系统语言与代码页兼容**：彻底免疫 Windows 各版本、日文系统语言包或不同 ANSI/OEM 代码页（如 CP936/CP932）干扰，选择中文目录（如 `E:\同步目录\`）不再发生 `E:\ͬ\` 乱码。
 * 🎨 **主题皮肤功能增强与 Win11 原生风格支持 (Issue #2)**：
   - **支持 Win11 强调色指示条 (`hilited_mark_color`)**：完整支持并解析 Win11 IME 经典的侧边高亮强调色条，内置 Win11 浅色与 Win11 暗色两套高质量皮肤预设；
   - **一键导出皮肤 YAML**：外观界面新增「导出皮肤 YAML」功能，支持将当前选中的任意皮肤一键导出为标准的 Rime YAML 配置并复制到剪贴板，方便跨设备迁移与社区分享；
   - **新增实时打字测试框**：在外观界面顶部提供即时输入测试框，无需切换外部应用即可随时呼出输入法，直观验证候选框排版、圆角、字体、中英切换及 Caps Lock 行为。
 * 🔗 **新增项目主页快速链接 (Issue #2)**：
   - 界面左上角版本徽章升级为可交互按钮，点击即可调用系统默认浏览器直达 GitHub 开源仓库主页。

### v0.2.2 版本更新摘要
 * ⚡ **双拼自定义短语智能识别与管理 (`custom_phrase_double.txt`)**：
   - **方案自动推导匹配**：检测到当前方案为双拼方案（如小鹤双拼、自然码双拼、微软双拼等）时，自动优先匹配加载 `custom_phrase_double.txt`，遵循 Rime 双拼两键成音规范，杜绝全拼短语编码冲突；
   - **双轨短语切换器**：在短语界面提供「全拼短语 (`custom_phrase.txt`)」与「双拼短语 (`custom_phrase_double.txt`)」一键切换，清晰展示各文件词条统计与「当前生效」推荐徽章；
   - **自动初始化与外设联动**：文件未生成时添加或保存自动生成合规模板；资源管理器定位与外部编辑器编辑精准指向对应文件。
 * 🛡️ **彻底解决部署无响应与高频点击白屏强制结束**：
   - **全局原子进程互斥锁 (`IS_DEPLOYING`)**：防止连续点击导致多个 `WeaselDeployer.exe` 进程并发争抢用户目录词库锁导致的挂起死锁；
   - **异步化与超时保护机制**：部署与同步命令改走异步线程池调度，设置 45 秒超时上限并注入 Windows `CREATE_NO_WINDOW` 标志，避免子进程卡死无限期阻塞 Tauri IPC 通道；
   - **全局部署加载模态防重入遮罩**：重新部署期间展示高保真全屏半透明遮罩与动态提示，全局锁定所有保存与部署按钮，从根本上防止用户狂点引发 Windows 系统级未响应（Ghost Window）判定、画面停止重绘（白屏）及强制关闭对话框。
 * 🔧 **其他优化**： 
   - 修复部分按钮颜色显示不正常。
   - 增加英语派生规则开关。
   - 删除部件拆字输入方案的显示。

### v0.2.1 版本更新摘要
 * 🛠️ **彻底消除 PowerShell 黑窗口**：在底层文件/文件夹选择器与编辑器调用中注入 Win32 `CREATE_NO_WINDOW` 标志，并绑定置顶前台句柄，点击「导入词库」不再闪现黑色控制台终端，纯净秒开原生文件窗口。
 * 🎨 **规范化导入图标**：将所有「导入新词库」按钮的图标从方向朝上的 `<Upload />` 替换为向下沉入托盘的 **`<Download />`**，符合通用 UI 导入规范。
 * 🧹 **方案扫描严格隔离 `build` 缓存**：杜绝部署产物缓存与历史幽灵方案的污染，仅扫描用户与系统真实根目录有效方案。
 * 🌟 **输入方案选单优先级与两段式管理**：支持首选默认方案标记（🌟）、上下移动次序调整、以及折叠展示本地未启用方案。
 * 📖 **手册专区按需呈现**：顶部 Tab 仅聚焦当前已激活启用的主力方案，并提供轻量级下拉菜单按需查阅未启用方案。
