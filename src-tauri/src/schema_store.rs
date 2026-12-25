use chrono::Utc;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

use crate::{backup, deployer};

const MANIFEST_FILE: &str = "weaseltune_installed_schemas.json";
const GITHUB_API_CACHE_TTL_SECS: u64 = 300;

static GITHUB_API_CACHE: OnceLock<Mutex<HashMap<String, (Instant, serde_json::Value)>>> =
    OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaVariantSpec {
    pub id: String,
    pub group: String, // "Base" | "Lite" | "Pure" | "Pro"
    pub label: String,
    pub description: String,
    pub asset_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaStoreItem {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub description: String,
    pub repo: String,
    pub repo_url: String,
    pub kind: String, // "schema" | "grammar"
    pub tags: Vec<String>,
    pub variants: Vec<SchemaVariantSpec>,
    pub default_variant: String,
    // Local installation state
    pub installed: bool,
    pub detected_locally: bool,
    pub installed_version: Option<String>,
    pub installed_variant: Option<String>,
    pub installed_updated_at: Option<String>,
    pub installed_at: Option<String>,
    #[serde(default)]
    pub installed_file_count: usize,
    #[serde(default)]
    pub installed_variants: Vec<String>,
    #[serde(default)]
    pub installed_variant_versions: HashMap<String, String>,
    // Remote update state (populated by check_updates)
    pub latest_version: Option<String>,
    pub latest_updated_at: Option<String>,
    pub latest_notes: Option<String>,
    pub download_url: Option<String>,
    pub asset_size_bytes: Option<u64>,
    pub has_update: bool,
    pub check_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstalledSchemaRecord {
    pub id: String,
    pub variant: String,
    pub version: String,
    pub updated_at: String,
    pub installed_at: String,
    pub source_url: String,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub variant_versions: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstalledSchemaManifest {
    pub records: HashMap<String, InstalledSchemaRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaInstallProgress {
    pub item_id: String,
    pub stage: String, // "backing_up" | "downloading" | "extracting" | "deploying" | "done" | "error"
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<u8>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaInstallResult {
    pub success: bool,
    pub item_id: String,
    pub version: String,
    pub variant: String,
    pub extracted_files: usize,
    pub skipped_user_files: usize,
    pub cleaned_old_files: usize,
    pub backup_id: Option<String>,
    pub deploy_message: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaUninstallResult {
    pub success: bool,
    pub item_id: String,
    pub removed_files: usize,
    pub backup_id: Option<String>,
    pub deploy_message: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone)]
struct ResolvedRemoteInfo {
    version: String,
    updated_at: String,
    notes: Option<String>,
    download_url: String,
    asset_size_bytes: Option<u64>,
}

pub fn wanxiang_variants() -> Vec<SchemaVariantSpec> {
    vec![
        SchemaVariantSpec {
            id: "base".to_string(),
            group: "Base".to_string(),
            label: "标准版 (Base)".to_string(),
            description: "带声调完整词库与全套 Lua 增强，适合纯全拼与纯双拼用户。".to_string(),
            asset_name: "rime-wanxiang-base.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "lite".to_string(),
            group: "Lite".to_string(),
            label: "轻量版 (Lite / 含 T9)".to_string(),
            description: "无声调词库，精简部分 Lua 功能，同时打包 T9 九键方案。".to_string(),
            asset_name: "rime-wanxiang-lite.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pure".to_string(),
            group: "Pure".to_string(),
            label: "精简版 (Pure)".to_string(),
            description: "最小词库、仅保留基础输入能力，适合 Win7 等不支持 Lua 插件的低版本环境。".to_string(),
            asset_name: "rime-wanxiang-pure.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-zrm".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 自然码辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成自然码双拼辅助码。".to_string(),
            asset_name: "rime-wanxiang-zrm-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-flypy".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 小鹤辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成小鹤双拼辅助码。".to_string(),
            asset_name: "rime-wanxiang-flypy-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-moqi".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 墨奇辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成墨奇辅助码。".to_string(),
            asset_name: "rime-wanxiang-moqi-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-tiger".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 虎码辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成虎码辅助码。".to_string(),
            asset_name: "rime-wanxiang-tiger-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-wubi".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 五笔辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成五笔辅助码。".to_string(),
            asset_name: "rime-wanxiang-wubi-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-hanxin".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 汉心辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成汉心辅助码。".to_string(),
            asset_name: "rime-wanxiang-hanxin-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-shouyou".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 首右辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成首右辅助码。".to_string(),
            asset_name: "rime-wanxiang-shouyou-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-shyplus".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 首右 Plus 辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成首右 Plus 辅助码。".to_string(),
            asset_name: "rime-wanxiang-shyplus-fuzhu.zip".to_string(),
        },
        SchemaVariantSpec {
            id: "pro-wx".to_string(),
            group: "Pro".to_string(),
            label: "Pro · 万象辅助".to_string(),
            description: "独立完整配置包（含词库，支持任意双拼挂载），集成万象自研辅助码。".to_string(),
            asset_name: "rime-wanxiang-wx-fuzhu.zip".to_string(),
        },
    ]
}

pub fn qwen_dict_variants() -> Vec<SchemaVariantSpec> {
    vec![
        SchemaVariantSpec {
            id: "cs_ai".to_string(),
            group: "Dict".to_string(),
            label: "计算机与 AI 术语 (cs_ai)".to_string(),
            description: "约 30 KB · 经 Qwen3-14B 贝叶斯领域增益校准的计算机科学与人工智能专业术语词库。".to_string(),
            asset_name: "cs_ai.dict.yaml.gz".to_string(),
        },
        SchemaVariantSpec {
            id: "web_slang".to_string(),
            group: "Dict".to_string(),
            label: "网络热词与流行语 (web_slang)".to_string(),
            description: "约 10 KB · 现代网络流行语、梗词与日常新词词频校准表。".to_string(),
            asset_name: "web_slang.dict.yaml.gz".to_string(),
        },
        SchemaVariantSpec {
            id: "moegirl".to_string(),
            group: "Dict".to_string(),
            label: "萌娘百科 / 二次元 (moegirl)".to_string(),
            description: "约 1.9 MB · 经 Qwen3-14B 校准的 ACG、游戏与二次元专有名词词库。".to_string(),
            asset_name: "moegirl.dict.yaml.gz".to_string(),
        },
        SchemaVariantSpec {
            id: "zhwiktionary".to_string(),
            group: "Dict".to_string(),
            label: "维基词典 (zhwiktionary)".to_string(),
            description: "约 1.6 MB · 中文维基词典通用词汇与成语校准词库。".to_string(),
            asset_name: "zhwiktionary.dict.yaml.gz".to_string(),
        },
        SchemaVariantSpec {
            id: "zhwiki".to_string(),
            group: "Dict".to_string(),
            label: "中文维基百科大词库 (zhwiki)".to_string(),
            description: "约 17.4 MB · 覆盖广泛百科实体、地名、人名与专业概念的大型词库。".to_string(),
            asset_name: "zhwiki.dict.yaml.gz".to_string(),
        },
        SchemaVariantSpec {
            id: "wanxiang_mixed".to_string(),
            group: "Dict".to_string(),
            label: "中英混输扩展 (wanxiang_mixed)".to_string(),
            description: "约 20 KB · 常见中英混合专有词（如 B站、AIGC、GPT 等）校准词库。".to_string(),
            asset_name: "wanxiang_mixed.dict.yaml.gz".to_string(),
        },
    ]
}

pub fn frost_cell_dict_variants() -> Vec<SchemaVariantSpec> {
    let entries: &[(&str, &str, &str)] = &[
        ("idiom", "成语词库 (idiom)", "约 1.6 MB · 白霜精选成语与常用四字格词库。"),
        ("literature", "文学诗词 (literature)", "约 1.4 MB · 文学名句、古典诗词与书面词汇。"),
        ("history", "历史人文 (history)", "约 455 KB · 历史事件、朝代、人物与典故词库。"),
        ("geography", "地理名胜 (geography)", "约 84 KB · 国内外地理名词、山川湖泊与风景名胜。"),
        ("place", "地名区划 (place)", "约 179 KB · 中国省市区县及常见地名行政区划。"),
        ("shulihua", "数理化理工 (shulihua)", "约 1.3 MB · 数学、物理、化学与理工科专业术语。"),
        ("medication", "医学医药 (medication)", "约 5.4 MB · 医学疾病、药品名与临床专业词库。"),
        ("food", "美食餐饮 (food)", "约 4.5 MB · 菜名、食材、地方小吃与餐饮词汇。"),
        ("game", "游戏电竞 (game)", "约 5.3 MB · 热门主机/PC/手游与电竞游戏词汇。"),
        ("sport", "体育运动 (sport)", "约 426 KB · 球类、田径、赛事与体育专业术语。"),
        ("animal", "动物生物 (animal)", "约 18 KB · 动物名称与常见生物词汇。"),
        ("chess", "象棋围棋 (chess)", "约 4 KB · 象棋、围棋与棋类基础术语。"),
        ("chess2", "棋牌扩展 (chess2)", "约 96 KB · 棋类定式、招法与扩展棋牌词库。"),
        ("computer", "计算机词汇 (computer)", "约 1 KB · 计算机与软件常见补充词汇。"),
        ("inputmethod", "输入法术语 (inputmethod)", "约 4 KB · 输入法、方案与字根相关专有词。"),
        ("industry_product", "工业与品牌产品 (industry_product)", "约 106 KB · 工业制造、数码品牌与常见产品型号。"),
        ("media", "传媒影视 (media)", "约 0.3 KB · 媒体、影视与新闻补充词条。"),
        ("music", "音乐艺术 (music)", "约 0.7 KB · 音乐曲目、乐理与艺术词汇。"),
        ("name", "常见人名 (name)", "约 126 KB · 高频中文姓名与常见人物名称。"),
        ("name2", "扩展人名 (name2)", "约 575 KB · 更全面的古今中外人名扩展库。"),
        ("exthot", "扩展热词 (exthot)", "约 49 KB · 热门流行词与近期网络高频补充词。"),
        ("luna", "明月拼音补充 (luna)", "约 2.2 MB · 源自明月拼音的传统通用词汇补充库。"),
        ("composite", "综合大细胞词库 (composite)", "约 20.7 MB · 白霜收录的超大型综合百科细胞词库（体积较大，按需选用）。"),
    ];
    entries
        .iter()
        .map(|(id, label, desc)| SchemaVariantSpec {
            id: (*id).to_string(),
            group: "Cell".to_string(),
            label: (*label).to_string(),
            description: (*desc).to_string(),
            asset_name: format!("{}.dict.yaml", id),
        })
        .collect()
}

fn base_catalog() -> Vec<SchemaStoreItem> {
    vec![
        SchemaStoreItem {
            id: "rime_ice_harry".to_string(),
            name: "雾凇拼音 · Harry 修改版".to_string(),
            subtitle: "harry10086/rime-ice".to_string(),
            description: "基于雾凇拼音深度增强，内置中英日词典释义（dict_comment，支持中译英/中译日切换及英译中）与 Markdown 语法词典，开箱即用。".to_string(),
            repo: "harry10086/rime-ice".to_string(),
            repo_url: "https://github.com/harry10086/rime-ice".to_string(),
            kind: "schema".to_string(),
            tags: vec!["推荐".to_string(), "中英日互译".to_string(), "Markdown词典".to_string(), "全拼/双拼".to_string()],
            variants: vec![],
            default_variant: "main".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/harry10086/rime-ice/archive/refs/heads/main.zip".to_string()),
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "rime_ice_official".to_string(),
            name: "雾凇拼音 · 官方原版".to_string(),
            subtitle: "iDvel/rime-ice".to_string(),
            description: "长期维护的现代简体拼音核心配置与精准词库，含全拼及自然码/小鹤/微软等 7 种双拼方案。".to_string(),
            repo: "iDvel/rime-ice".to_string(),
            repo_url: "https://github.com/iDvel/rime-ice".to_string(),
            kind: "schema".to_string(),
            tags: vec!["经典原版".to_string(), "全拼/双拼".to_string(), "轻量纯净".to_string()],
            variants: vec![],
            default_variant: "nightly".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/iDvel/rime-ice/releases/download/nightly/full.zip".to_string()),
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "wanxiang".to_string(),
            name: "万象拼音".to_string(),
            subtitle: "amzxyz/rime-wanxiang".to_string(),
            description: "新一代带声调词库与语法模型拼音方案，支持全拼、简拼、双拼、九键、超级提示与快捷键手动调序。".to_string(),
            repo: "amzxyz/rime-wanxiang".to_string(),
            repo_url: "https://github.com/amzxyz/rime-wanxiang".to_string(),
            kind: "schema".to_string(),
            tags: vec!["Base/Lite/Pure/Pro".to_string(), "语法模型".to_string(), "声调辅助".to_string()],
            variants: wanxiang_variants(),
            default_variant: "base".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: None,
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "wanxiang_grammar".to_string(),
            name: "万象拼音语言模型 (LTS)".to_string(),
            subtitle: "wanxiang-lts-zh-hans.gram".to_string(),
            description: "Octagram 简体中文长句语言模型（约 364 MB），下载后直接放置于用户配置目录，可用于万象/雾凇/白霜/薄荷整句预测。".to_string(),
            repo: "amzxyz/RIME-LMDG".to_string(),
            repo_url: "https://github.com/amzxyz/RIME-LMDG".to_string(),
            kind: "grammar".to_string(),
            tags: vec!["语言模型".to_string(), "整句预测".to_string(), ".gram".to_string()],
            variants: vec![],
            default_variant: "LTS".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/amzxyz/RIME-LMDG/releases/download/LTS/wanxiang-lts-zh-hans.gram".to_string()),
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "qwen14b_grammar".to_string(),
            name: "Qwen3-14B 轻量语法模型".to_string(),
            subtitle: "qwen14b-zh-hans.gram".to_string(),
            description: "由 Qwen3-14B-Base 离线蒸馏的超轻量 Octagram 语法模型（下载仅 9.4 MB，解压 11.4 MB，含 103 万条高 PMI 搭配，0 延迟查表），技术/日常整句表现优异。".to_string(),
            repo: "mizorewww/rime-qwen-freq".to_string(),
            repo_url: "https://github.com/mizorewww/rime-qwen-freq".to_string(),
            kind: "grammar".to_string(),
            tags: vec!["超轻量 11MB".to_string(), "Qwen3-14B 蒸馏".to_string(), ".gram".to_string()],
            variants: vec![],
            default_variant: "latest".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/mizorewww/rime-qwen-freq/releases/latest/download/qwen14b-zh-hans.gram.gz".to_string()),
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "qwen14b_dicts".to_string(),
            name: "Qwen3-14B 校准扩展词库（按需选装）".to_string(),
            subtitle: "mizorewww/rime-qwen-freq".to_string(),
            description: "基于 Qwen3-14B 重新校准词频的 6 份高质量扩展词典，下载并自动解压至 custom_dicts/ 目录，可直接在「拼音方案与词库 → 自定义外挂词库」中自由勾选挂载。".to_string(),
            repo: "mizorewww/rime-qwen-freq".to_string(),
            repo_url: "https://github.com/mizorewww/rime-qwen-freq".to_string(),
            kind: "dict".to_string(),
            tags: vec!["词频校准".to_string(), "按需多选".to_string(), "无损外挂".to_string()],
            variants: qwen_dict_variants(),
            default_variant: "cs_ai".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: None,
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "frost_cell_dicts".to_string(),
            name: "白霜拼音 · 分类细胞词库（23 类按需选装）".to_string(),
            subtitle: "gaboolic/rime-frost · cn_dicts_cell".to_string(),
            description: "白霜拼音官方维护的 23 个细分领域细胞词库（成语、诗词、医学、美食、游戏、数理化、历史、地名等），下载至 custom_dicts/ 目录即可在「拼音方案与词库 → 自定义外挂词库」中自由勾选挂载。".to_string(),
            repo: "gaboolic/rime-frost".to_string(),
            repo_url: "https://github.com/gaboolic/rime-frost/tree/master/cn_dicts_cell".to_string(),
            kind: "dict".to_string(),
            tags: vec!["23个细分领域".to_string(), "白霜细胞词库".to_string(), "按需多选".to_string()],
            variants: frost_cell_dict_variants(),
            default_variant: "idiom".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: None,
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "rime_mint".to_string(),
            name: "薄荷拼音 (oh-my-rime)".to_string(),
            subtitle: "Mintimate/oh-my-rime".to_string(),
            description: "清爽易用的全拼/双拼/五笔综合方案，内置实时带调拼音显示、计算器、农历日期与丰富快捷指令。".to_string(),
            repo: "Mintimate/oh-my-rime".to_string(),
            repo_url: "https://github.com/Mintimate/oh-my-rime".to_string(),
            kind: "schema".to_string(),
            tags: vec!["全拼/双拼/五笔".to_string(), "带调拼音".to_string(), "开箱即用".to_string()],
            variants: vec![],
            default_variant: "main".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/Mintimate/oh-my-rime/archive/refs/heads/main.zip".to_string()),
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "rime_frost".to_string(),
            name: "白霜拼音".to_string(),
            subtitle: "gaboolic/rime-frost".to_string(),
            description: "基于雾凇构建并大幅扩充词库与辅助码能力，内置中英翻译、拆字提示、固顶开关与冷词降频过滤。".to_string(),
            repo: "gaboolic/rime-frost".to_string(),
            repo_url: "https://github.com/gaboolic/rime-frost".to_string(),
            kind: "schema".to_string(),
            tags: vec!["大词库".to_string(), "全拼/双拼".to_string(), "固顶/拆字".to_string()],
            variants: vec![],
            default_variant: "release".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: None,
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
        SchemaStoreItem {
            id: "shi_emoji".to_string(),
            name: "诗Emoji · 智能候选表情联想".to_string(),
            subtitle: "YebaiZhao/rime-shi-emoji".to_string(),
            description: "为中文候选词提供轻量语义 Emoji 预览（仅高亮项显示，不改变候选顺序，默认关闭需按需启用）。Windows 小狼毫推荐开启主键区 0 键快捷上屏；Alt+0 / Alt+回车 仅在 macOS 或部分前端稳定可用。".to_string(),
            repo: "YebaiZhao/rime-shi-emoji".to_string(),
            repo_url: "https://github.com/YebaiZhao/rime-shi-emoji".to_string(),
            kind: "plugin".to_string(),
            tags: vec!["可选 Lua 插件".to_string(), "主键区 0 键上屏".to_string(), "MIT 开源".to_string(), "默认关闭".to_string()],
            variants: vec![],
            default_variant: "latest".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
            installed_variants: vec![],
            installed_variant_versions: HashMap::new(),
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/YebaiZhao/rime-shi-emoji/releases/latest/download/rime-shi-emoji-runtime.zip".to_string()),
            asset_size_bytes: None,
            has_update: false,
            check_error: None,
        },
    ]
}

pub fn load_manifest(user_dir: &str) -> InstalledSchemaManifest {
    let path = Path::new(user_dir).join(MANIFEST_FILE);
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(manifest) = serde_json::from_str::<InstalledSchemaManifest>(&content) {
            return manifest;
        }
    }
    InstalledSchemaManifest::default()
}

pub fn save_manifest(user_dir: &str, manifest: &InstalledSchemaManifest) -> Result<(), String> {
    let path = Path::new(user_dir).join(MANIFEST_FILE);
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("序列化方案清单失败: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("写入方案清单失败: {e}"))
}

fn is_harry_rime_ice_installed(base: &Path) -> bool {
    let schema_path = base.join("rime_ice.schema.yaml");
    if !schema_path.exists() {
        return false;
    }
    if let Ok(content) = fs::read_to_string(&schema_path) {
        if content.contains("dict_comment_filter")
            || content.contains("markdown_translator")
            || content.contains("markdown_processor")
        {
            return true;
        }
    }
    false
}

fn detect_installed_dicts_for(base: &Path, variants: Vec<SchemaVariantSpec>) -> Vec<String> {
    variants
        .into_iter()
        .filter(|v| base.join("custom_dicts").join(format!("{}.dict.yaml", v.id)).exists())
        .map(|v| v.id)
        .collect()
}

fn detect_local_presence(user_dir: &str, item_id: &str) -> bool {
    let base = Path::new(user_dir);
    match item_id {
        "rime_ice_harry" => is_harry_rime_ice_installed(base),
        "rime_ice_official" => {
            base.join("rime_ice.schema.yaml").exists() && !is_harry_rime_ice_installed(base)
        }
        "wanxiang" => {
            base.join("wanxiang.schema.yaml").exists()
                || base.join("wanxiang_pro.schema.yaml").exists()
                || base.join("wanxiang_lite.schema.yaml").exists()
                || base.join("wanxiang_pure.schema.yaml").exists()
        }
        "wanxiang_grammar" => base.join("wanxiang-lts-zh-hans.gram").exists(),
        "qwen14b_grammar" => base.join("qwen14b-zh-hans.gram").exists(),
        "qwen14b_dicts" => !detect_installed_dicts_for(base, qwen_dict_variants()).is_empty(),
        "frost_cell_dicts" => !detect_installed_dicts_for(base, frost_cell_dict_variants()).is_empty(),
        "rime_mint" => {
            base.join("rime_mint.schema.yaml").exists()
                || base.join("rime_mint_flypy.schema.yaml").exists()
        }
        "rime_frost" => {
            base.join("rime_frost.schema.yaml").exists()
                || base.join("rime_frost_double_pinyin.schema.yaml").exists()
        }
        "shi_emoji" => base.join("lua").join("shi_emoji").join("filter.lua").exists(),
        _ => false,
    }
}

pub fn get_catalog_with_local_state(user_dir: &str) -> Vec<SchemaStoreItem> {
    let manifest = load_manifest(user_dir);
    let base = Path::new(user_dir);
    let mut items = base_catalog();
    for item in &mut items {
        if item.id == "qwen14b_dicts" {
            item.installed_variants = detect_installed_dicts_for(base, qwen_dict_variants());
        } else if item.id == "frost_cell_dicts" {
            item.installed_variants = detect_installed_dicts_for(base, frost_cell_dict_variants());
        }
        let local_present = detect_local_presence(user_dir, &item.id);
        item.detected_locally = local_present;
        if local_present {
            item.installed = true;
            if let Some(rec) = manifest.records.get(&item.id) {
                item.installed_version = Some(rec.version.clone());
                item.installed_variant = Some(rec.variant.clone());
                item.installed_updated_at = Some(rec.updated_at.clone());
                item.installed_at = Some(rec.installed_at.clone());
                item.installed_file_count = rec.files.len();
                item.installed_variant_versions = rec.variant_versions.clone();
            }
        }
    }
    items
}

pub fn apply_mirror_url(raw_url: &str, mirror_prefix: Option<&str>) -> String {
    let Some(prefix) = mirror_prefix else {
        return raw_url.to_string();
    };
    let trimmed = prefix.trim();
    if trimmed.is_empty() {
        return raw_url.to_string();
    }
    if raw_url.starts_with(trimmed) {
        return raw_url.to_string();
    }
    let normalized = if trimmed.ends_with('/') {
        trimmed.to_string()
    } else {
        format!("{}/", trimmed)
    };
    format!("{}{}", normalized, raw_url)
}

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("WeaselTune/", env!("CARGO_PKG_VERSION"), " (Rime Schema Manager)"))
        .connect_timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("初始化网络客户端失败: {e}"))
}

async fn fetch_github_json(client: &reqwest::Client, url: &str) -> Result<serde_json::Value, String> {
    let cache = GITHUB_API_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some((ts, val)) = guard.get(url) {
            if ts.elapsed() < Duration::from_secs(GITHUB_API_CACHE_TTL_SECS) {
                return Ok(val.clone());
            }
        }
    }

    let resp = client
        .get(url)
        .header("Accept", "application/vnd.github.v3+json")
        .send()
        .await
        .map_err(|e| format!("请求 GitHub 失败: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let code = status.as_u16();
        if code == 403 || code == 429 {
            return Err(format!(
                "GitHub API 触发限流 (HTTP {})：匿名配额已用尽 (60次/小时)，约 1 小时内重置；下载直链不受影响",
                code
            ));
        }
        return Err(format!("GitHub API 返回 HTTP {}", code));
    }

    let val = resp
        .json::<serde_json::Value>()
        .await
        .map_err(|e| format!("解析 GitHub 响应失败: {e}"))?;

    if let Ok(mut guard) = cache.lock() {
        guard.insert(url.to_string(), (Instant::now(), val.clone()));
    }
    Ok(val)
}

/// 当 api.github.com 触发 403/429 限流时，通过 github.com/{repo}/releases/latest 的 302 重定向获取最新 tag（不受 API 60次/小时限制）
pub(crate) async fn resolve_latest_tag_via_web_redirect(
    client: &reqwest::Client,
    repo: &str,
) -> Option<String> {
    let url = format!("https://github.com/{}/releases/latest", repo);
    let resp = client.get(&url).send().await.ok()?;
    let final_url = resp.url().as_str();
    let (_, tag) = final_url.rsplit_once("/releases/tag/")?;
    let clean = tag.split(['?', '#']).next()?.trim();
    if clean.is_empty() {
        None
    } else {
        Some(clean.to_string())
    }
}

async fn resolve_remote_info(
    client: &reqwest::Client,
    item_id: &str,
    variant_id: Option<&str>,
) -> Result<ResolvedRemoteInfo, String> {
    match item_id {
        "rime_ice_harry" => {
            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/harry10086/rime-ice/commits/main",
            )
            .await?;
            let sha = v
                .get("sha")
                .and_then(|s| s.as_str())
                .unwrap_or("main");
            let short_sha: String = sha.chars().take(7).collect();
            let date = v
                .pointer("/commit/committer/date")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            let msg = v
                .pointer("/commit/message")
                .and_then(|s| s.as_str())
                .map(|m| m.lines().next().unwrap_or("").to_string());
            Ok(ResolvedRemoteInfo {
                version: short_sha,
                updated_at: date,
                notes: msg,
                download_url: "https://github.com/harry10086/rime-ice/archive/refs/heads/main.zip"
                    .to_string(),
                asset_size_bytes: None,
            })
        }
        "rime_ice_official" => {
            // Prefer nightly release's full.zip; fall back to main branch archive
            if let Ok(v) = fetch_github_json(
                client,
                "https://api.github.com/repos/iDvel/rime-ice/releases/tags/nightly",
            )
            .await
            {
                if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
                    if let Some(full) = assets
                        .iter()
                        .find(|a| a.get("name").and_then(|n| n.as_str()) == Some("full.zip"))
                    {
                        let updated_at = full
                            .get("updated_at")
                            .and_then(|s| s.as_str())
                            .unwrap_or("")
                            .to_string();
                        let dl = full
                            .get("browser_download_url")
                            .and_then(|s| s.as_str())
                            .unwrap_or("https://github.com/iDvel/rime-ice/releases/download/nightly/full.zip")
                            .to_string();
                        let size = full.get("size").and_then(|s| s.as_u64());
                        let ver = if updated_at.len() >= 10 {
                            format!("nightly-{}", &updated_at[..10])
                        } else {
                            "nightly".to_string()
                        };
                        return Ok(ResolvedRemoteInfo {
                            version: ver,
                            updated_at,
                            notes: Some("官方 nightly 完整发布包 (full.zip)".to_string()),
                            download_url: dl,
                            asset_size_bytes: size,
                        });
                    }
                }
            }

            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/iDvel/rime-ice/commits/main",
            )
            .await?;
            let short_sha: String = v
                .get("sha")
                .and_then(|s| s.as_str())
                .unwrap_or("main")
                .chars()
                .take(7)
                .collect();
            let date = v
                .pointer("/commit/committer/date")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            Ok(ResolvedRemoteInfo {
                version: short_sha,
                updated_at: date,
                notes: None,
                download_url: "https://github.com/iDvel/rime-ice/archive/refs/heads/main.zip"
                    .to_string(),
                asset_size_bytes: None,
            })
        }
        "wanxiang" => {
            let variants = wanxiang_variants();
            let chosen_variant = variant_id
                .and_then(|vid| variants.iter().find(|x| x.id == vid))
                .unwrap_or(&variants[0]);

            match fetch_github_json(
                client,
                "https://api.github.com/repos/amzxyz/rime-wanxiang/releases/latest",
            )
            .await
            {
                Ok(v) => {
                    let tag = v
                        .get("tag_name")
                        .and_then(|s| s.as_str())
                        .unwrap_or("latest")
                        .to_string();
                    let published_at = v
                        .get("published_at")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    let assets = v.get("assets").and_then(|a| a.as_array());
                    let matched_asset = assets.and_then(|arr| {
                        arr.iter().find(|a| {
                            a.get("name").and_then(|n| n.as_str()) == Some(chosen_variant.asset_name.as_str())
                        })
                    });
                    let dl = matched_asset
                        .and_then(|a| a.get("browser_download_url").and_then(|s| s.as_str()))
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| {
                            format!(
                                "https://github.com/amzxyz/rime-wanxiang/releases/download/{}/{}",
                                tag, chosen_variant.asset_name
                            )
                        });
                    let size = matched_asset.and_then(|a| a.get("size").and_then(|s| s.as_u64()));

                    Ok(ResolvedRemoteInfo {
                        version: tag,
                        updated_at: published_at,
                        notes: Some(format!("{} ({})", chosen_variant.label, chosen_variant.asset_name)),
                        download_url: dl,
                        asset_size_bytes: size,
                    })
                }
                Err(err) => {
                    if let Some(tag) = resolve_latest_tag_via_web_redirect(client, "amzxyz/rime-wanxiang").await {
                        Ok(ResolvedRemoteInfo {
                            version: tag.clone(),
                            updated_at: String::new(),
                            notes: Some(format!("{} ({})", chosen_variant.label, chosen_variant.asset_name)),
                            download_url: format!(
                                "https://github.com/amzxyz/rime-wanxiang/releases/download/{}/{}",
                                tag, chosen_variant.asset_name
                            ),
                            asset_size_bytes: None,
                        })
                    } else {
                        Err(err)
                    }
                }
            }
        }
        "wanxiang_grammar" => {
            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/amzxyz/RIME-LMDG/releases/tags/LTS",
            )
            .await?;
            let assets = v.get("assets").and_then(|a| a.as_array());
            let gram = assets.and_then(|arr| {
                arr.iter().find(|a| {
                    a.get("name").and_then(|n| n.as_str()) == Some("wanxiang-lts-zh-hans.gram")
                })
            });
            let updated_at = gram
                .and_then(|a| a.get("updated_at").and_then(|s| s.as_str()))
                .or_else(|| v.get("published_at").and_then(|s| s.as_str()))
                .unwrap_or("")
                .to_string();
            let size = gram.and_then(|a| a.get("size").and_then(|s| s.as_u64()));
            let dl = gram
                .and_then(|a| a.get("browser_download_url").and_then(|s| s.as_str()))
                .unwrap_or("https://github.com/amzxyz/RIME-LMDG/releases/download/LTS/wanxiang-lts-zh-hans.gram")
                .to_string();
            let version = if updated_at.len() >= 10 {
                format!("LTS-{}", &updated_at[..10])
            } else {
                "LTS".to_string()
            };
            Ok(ResolvedRemoteInfo {
                version,
                updated_at,
                notes: Some("万象简体中文 LTS Octagram 语法模型".to_string()),
                download_url: dl,
                asset_size_bytes: size,
            })
        }
        "qwen14b_grammar" => {
            match fetch_github_json(
                client,
                "https://api.github.com/repos/mizorewww/rime-qwen-freq/releases/latest",
            )
            .await
            {
                Ok(v) => {
                    let tag = v
                        .get("tag_name")
                        .and_then(|s| s.as_str())
                        .unwrap_or("latest")
                        .to_string();
                    let published_at = v
                        .get("published_at")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    let asset = v.get("assets").and_then(|a| a.as_array()).and_then(|arr| {
                        arr.iter().find(|a| {
                            a.get("name").and_then(|n| n.as_str()) == Some("qwen14b-zh-hans.gram.gz")
                        })
                    });
                    let dl = asset
                        .and_then(|a| a.get("browser_download_url").and_then(|s| s.as_str()))
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| {
                            format!(
                                "https://github.com/mizorewww/rime-qwen-freq/releases/download/{}/qwen14b-zh-hans.gram.gz",
                                tag
                            )
                        });
                    let size = asset.and_then(|a| a.get("size").and_then(|s| s.as_u64()));
                    Ok(ResolvedRemoteInfo {
                        version: tag,
                        updated_at: published_at,
                        notes: Some("Qwen3-14B-Base 离线蒸馏轻量语法模型 (qwen14b-zh-hans.gram)".to_string()),
                        download_url: dl,
                        asset_size_bytes: size,
                    })
                }
                Err(err) => {
                    if let Some(tag) = resolve_latest_tag_via_web_redirect(client, "mizorewww/rime-qwen-freq").await {
                        Ok(ResolvedRemoteInfo {
                            version: tag.clone(),
                            updated_at: String::new(),
                            notes: Some("Qwen3-14B-Base 离线蒸馏轻量语法模型 (qwen14b-zh-hans.gram)".to_string()),
                            download_url: format!(
                                "https://github.com/mizorewww/rime-qwen-freq/releases/download/{}/qwen14b-zh-hans.gram.gz",
                                tag
                            ),
                            asset_size_bytes: None,
                        })
                    } else {
                        Err(err)
                    }
                }
            }
        }
        "qwen14b_dicts" => {
            let variants = qwen_dict_variants();
            let chosen = variant_id
                .and_then(|vid| variants.iter().find(|x| x.id == vid))
                .unwrap_or(&variants[0]);
            match fetch_github_json(
                client,
                "https://api.github.com/repos/mizorewww/rime-qwen-freq/releases/latest",
            )
            .await
            {
                Ok(v) => {
                    let tag = v
                        .get("tag_name")
                        .and_then(|s| s.as_str())
                        .unwrap_or("latest")
                        .to_string();
                    let published_at = v
                        .get("published_at")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    let asset = v.get("assets").and_then(|a| a.as_array()).and_then(|arr| {
                        arr.iter().find(|a| {
                            a.get("name").and_then(|n| n.as_str()) == Some(chosen.asset_name.as_str())
                        })
                    });
                    let dl = asset
                        .and_then(|a| a.get("browser_download_url").and_then(|s| s.as_str()))
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| {
                            format!(
                                "https://github.com/mizorewww/rime-qwen-freq/releases/download/{}/{}",
                                tag, chosen.asset_name
                            )
                        });
                    let size = asset.and_then(|a| a.get("size").and_then(|s| s.as_u64()));
                    Ok(ResolvedRemoteInfo {
                        version: tag,
                        updated_at: published_at,
                        notes: Some(format!("{} ({})", chosen.label, chosen.asset_name)),
                        download_url: dl,
                        asset_size_bytes: size,
                    })
                }
                Err(err) => {
                    if let Some(tag) = resolve_latest_tag_via_web_redirect(client, "mizorewww/rime-qwen-freq").await {
                        Ok(ResolvedRemoteInfo {
                            version: tag.clone(),
                            updated_at: String::new(),
                            notes: Some(format!("{} ({})", chosen.label, chosen.asset_name)),
                            download_url: format!(
                                "https://github.com/mizorewww/rime-qwen-freq/releases/download/{}/{}",
                                tag, chosen.asset_name
                            ),
                            asset_size_bytes: None,
                        })
                    } else {
                        Err(err)
                    }
                }
            }
        }
        "frost_cell_dicts" => {
            let variants = frost_cell_dict_variants();
            let chosen = variant_id
                .and_then(|vid| variants.iter().find(|x| x.id == vid))
                .unwrap_or(&variants[0]);
            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/gaboolic/rime-frost/commits?path=cn_dicts_cell&per_page=1",
            )
            .await?;
            let first = v.as_array().and_then(|arr| arr.first());
            let short_sha: String = first
                .and_then(|c| c.get("sha").and_then(|s| s.as_str()))
                .unwrap_or("master")
                .chars()
                .take(7)
                .collect();
            let date = first
                .and_then(|c| c.pointer("/commit/committer/date").and_then(|s| s.as_str()))
                .unwrap_or("")
                .to_string();
            let dl = format!(
                "https://raw.githubusercontent.com/gaboolic/rime-frost/master/cn_dicts_cell/{}",
                chosen.asset_name
            );
            Ok(ResolvedRemoteInfo {
                version: short_sha,
                updated_at: date,
                notes: Some(format!("{} (cn_dicts_cell/{})", chosen.label, chosen.asset_name)),
                download_url: dl,
                asset_size_bytes: None,
            })
        }
        "rime_mint" => {
            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/Mintimate/oh-my-rime/commits/main",
            )
            .await?;
            let short_sha: String = v
                .get("sha")
                .and_then(|s| s.as_str())
                .unwrap_or("main")
                .chars()
                .take(7)
                .collect();
            let date = v
                .pointer("/commit/committer/date")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            let msg = v
                .pointer("/commit/message")
                .and_then(|s| s.as_str())
                .map(|m| m.lines().next().unwrap_or("").to_string());
            Ok(ResolvedRemoteInfo {
                version: short_sha,
                updated_at: date,
                notes: msg,
                download_url: "https://github.com/Mintimate/oh-my-rime/archive/refs/heads/main.zip"
                    .to_string(),
                asset_size_bytes: None,
            })
        }
        "rime_frost" => {
            if let Ok(v) = fetch_github_json(
                client,
                "https://api.github.com/repos/gaboolic/rime-frost/releases/latest",
            )
            .await
            {
                let tag = v
                    .get("tag_name")
                    .and_then(|s| s.as_str())
                    .unwrap_or("latest")
                    .to_string();
                let published_at = v
                    .get("published_at")
                    .and_then(|s| s.as_str())
                    .unwrap_or("")
                    .to_string();
                let asset = v.get("assets").and_then(|a| a.as_array()).and_then(|arr| {
                    arr.iter().find(|a| {
                        a.get("name").and_then(|n| n.as_str()) == Some("rime-frost-schemas.zip")
                    })
                });
                if let Some(a) = asset {
                    let dl = a
                        .get("browser_download_url")
                        .and_then(|s| s.as_str())
                        .unwrap_or("https://github.com/gaboolic/rime-frost/archive/refs/heads/master.zip")
                        .to_string();
                    let size = a.get("size").and_then(|s| s.as_u64());
                    return Ok(ResolvedRemoteInfo {
                        version: tag,
                        updated_at: published_at,
                        notes: Some("白霜官方发布包 (rime-frost-schemas.zip)".to_string()),
                        download_url: dl,
                        asset_size_bytes: size,
                    });
                }
            }

            match fetch_github_json(
                client,
                "https://api.github.com/repos/gaboolic/rime-frost/commits/master",
            )
            .await
            {
                Ok(v) => {
                    let short_sha: String = v
                        .get("sha")
                        .and_then(|s| s.as_str())
                        .unwrap_or("master")
                        .chars()
                        .take(7)
                        .collect();
                    let date = v
                        .pointer("/commit/committer/date")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    Ok(ResolvedRemoteInfo {
                        version: short_sha,
                        updated_at: date,
                        notes: None,
                        download_url: "https://github.com/gaboolic/rime-frost/archive/refs/heads/master.zip"
                            .to_string(),
                        asset_size_bytes: None,
                    })
                }
                Err(err) => {
                    if let Some(tag) = resolve_latest_tag_via_web_redirect(client, "gaboolic/rime-frost").await {
                        Ok(ResolvedRemoteInfo {
                            version: tag.clone(),
                            updated_at: String::new(),
                            notes: Some("白霜官方发布包 (rime-frost-schemas.zip)".to_string()),
                            download_url: format!(
                                "https://github.com/gaboolic/rime-frost/releases/download/{}/rime-frost-schemas.zip",
                                tag
                            ),
                            asset_size_bytes: None,
                        })
                    } else {
                        Err(err)
                    }
                }
            }
        }
        "shi_emoji" => {
            match fetch_github_json(
                client,
                "https://api.github.com/repos/YebaiZhao/rime-shi-emoji/releases/latest",
            )
            .await
            {
                Ok(v) => {
                    let tag = v
                        .get("tag_name")
                        .and_then(|s| s.as_str())
                        .unwrap_or("latest")
                        .to_string();
                    let published_at = v
                        .get("published_at")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    let asset = v.get("assets").and_then(|a| a.as_array()).and_then(|arr| {
                        arr.iter().find(|a| {
                            a.get("name").and_then(|n| n.as_str()) == Some("rime-shi-emoji-runtime.zip")
                        })
                    });
                    let dl = asset
                        .and_then(|a| a.get("browser_download_url").and_then(|s| s.as_str()))
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| {
                            format!(
                                "https://github.com/YebaiZhao/rime-shi-emoji/releases/download/{}/rime-shi-emoji-runtime.zip",
                                tag
                            )
                        });
                    let size = asset.and_then(|a| a.get("size").and_then(|s| s.as_u64()));
                    Ok(ResolvedRemoteInfo {
                        version: tag,
                        updated_at: published_at,
                        notes: Some("诗Emoji 官方运行时压缩包 (rime-shi-emoji-runtime.zip)".to_string()),
                        download_url: dl,
                        asset_size_bytes: size,
                    })
                }
                Err(err) => {
                    if let Some(tag) = resolve_latest_tag_via_web_redirect(client, "YebaiZhao/rime-shi-emoji").await {
                        Ok(ResolvedRemoteInfo {
                            version: tag.clone(),
                            updated_at: String::new(),
                            notes: Some("诗Emoji 官方运行时压缩包 (rime-shi-emoji-runtime.zip)".to_string()),
                            download_url: format!(
                                "https://github.com/YebaiZhao/rime-shi-emoji/releases/download/{}/rime-shi-emoji-runtime.zip",
                                tag
                            ),
                            asset_size_bytes: None,
                        })
                    } else {
                        Err(err)
                    }
                }
            }
        }
        other => Err(format!("未知的方案 ID: {}", other)),
    }
}

pub fn compute_has_update(
    installed_version: Option<&str>,
    installed_updated_at: Option<&str>,
    latest_version: &str,
    latest_updated_at: &str,
) -> bool {
    let Some(cur_ver) = installed_version else {
        return false;
    };
    if cur_ver.trim() != latest_version.trim() {
        return true;
    }
    if let Some(cur_date) = installed_updated_at {
        if !cur_date.is_empty() && !latest_updated_at.is_empty() && cur_date != latest_updated_at {
            return true;
        }
    }
    false
}

pub async fn check_all_updates(
    user_dir: &str,
    selected_variants: Option<HashMap<String, String>>,
    only_item_id: Option<String>,
) -> Result<Vec<SchemaStoreItem>, String> {
    let client = build_http_client()?;
    let items = get_catalog_with_local_state(user_dir);
    let variants_map = selected_variants.unwrap_or_default();

    let futures = items.into_iter().map(|mut item| {
        let client = client.clone();
        let chosen_var = variants_map
            .get(&item.id)
            .cloned()
            .or_else(|| item.installed_variant.clone())
            .or_else(|| Some(item.default_variant.clone()));
        let should_check = match only_item_id.as_deref() {
            Some(target) => item.id == target,
            None => true,
        };

        async move {
            if !should_check {
                return item;
            }
            match resolve_remote_info(&client, &item.id, chosen_var.as_deref()).await {
                Ok(info) => {
                    let effective_installed_ver: Option<&str> = if item.kind == "dict" {
                        chosen_var
                            .as_deref()
                            .and_then(|v| item.installed_variant_versions.get(v).map(|s| s.as_str()))
                            .or(item.installed_version.as_deref())
                    } else {
                        item.installed_version.as_deref()
                    };
                    item.has_update = compute_has_update(
                        effective_installed_ver,
                        if item.kind == "dict" {
                            None
                        } else {
                            item.installed_updated_at.as_deref()
                        },
                        &info.version,
                        &info.updated_at,
                    );
                    item.latest_version = Some(info.version);
                    item.latest_updated_at = Some(info.updated_at);
                    item.latest_notes = info.notes;
                    item.download_url = Some(info.download_url);
                    item.asset_size_bytes = info.asset_size_bytes;
                    item.check_error = None;
                }
                Err(err) => {
                    item.check_error = Some(err);
                }
            }
            item
        }
    });

    Ok(futures_util::future::join_all(futures).await)
}

fn should_skip_repo_meta(rel_path: &Path) -> bool {
    let mut comps = rel_path.components();
    let Some(first) = comps.next() else {
        return true;
    };
    let first_str = first.as_os_str().to_string_lossy();
    let lower_first = first_str.to_ascii_lowercase();
    if matches!(
        lower_first.as_str(),
        ".git" | ".github" | "__macosx" | "weaseltune_backups" | "build" | "sync"
    ) {
        return true;
    }
    if lower_first.ends_with(".userdb") {
        return true;
    }
    if let Some(fname) = rel_path.file_name().and_then(|n| n.to_str()) {
        let lf = fname.to_ascii_lowercase();
        if matches!(
            lf.as_str(),
            ".gitignore" | ".gitattributes" | ".ds_store" | "thumbs.db" | "weaseltune_installed_schemas.json"
        ) {
            return true;
        }
    }
    false
}

fn should_preserve_user_file(rel_path: &Path, dest_path: &Path) -> bool {
    if let Some(fname) = rel_path.file_name().and_then(|n| n.to_str()) {
        let lf = fname.to_ascii_lowercase();
        // Never overwrite user custom patches or Rime identity/user state files
        if lf.ends_with(".custom.yaml")
            || lf == "installation.yaml"
            || lf == "user.yaml"
            || lf == MANIFEST_FILE
        {
            return true;
        }
        // Preserve existing custom_phrase.txt so updates never wipe user's personal phrases
        if lf == "custom_phrase.txt" && dest_path.exists() {
            return true;
        }
    }
    false
}

fn detect_single_wrapper_dir(archive: &mut zip::ZipArchive<fs::File>) -> Option<String> {
    let known_rime_dirs: HashSet<&str> = [
        "lua",
        "opencc",
        "cn_dicts",
        "en_dicts",
        "dicts",
        "others",
        "custom",
        "cn_dicts_dazhu",
        "cn_dicts_cell",
        "dicts_base",
        "melt_eng",
        "radical_pinyin",
        "wanxiang",
    ]
    .into_iter()
    .collect();

    let mut top_dirs: HashSet<String> = HashSet::new();
    let mut has_root_file = false;

    for i in 0..archive.len() {
        let Ok(file) = archive.by_index(i) else {
            continue;
        };
        let Some(enclosed) = file.enclosed_name() else {
            continue;
        };
        let parts: Vec<String> = enclosed
            .components()
            .filter_map(|c| match c {
                Component::Normal(os) => Some(os.to_string_lossy().to_string()),
                _ => None,
            })
            .collect();
        if parts.is_empty() {
            continue;
        }
        if parts[0].eq_ignore_ascii_case("__MACOSX") {
            continue;
        }
        if parts.len() == 1 && !file.is_dir() {
            has_root_file = true;
            break;
        }
        top_dirs.insert(parts[0].clone());
        if top_dirs.len() > 1 {
            break;
        }
    }

    if !has_root_file && top_dirs.len() == 1 {
        let only = top_dirs.into_iter().next().unwrap();
        if !known_rime_dirs.contains(only.to_ascii_lowercase().as_str()) {
            return Some(only);
        }
    }
    None
}

fn normalize_rel_path(rel_path: &Path) -> String {
    rel_path
        .components()
        .filter_map(|c| match c {
            Component::Normal(os) => Some(os.to_string_lossy().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn is_protected_user_rel_path(rel_path: &Path) -> bool {
    let mut comps = rel_path.components();
    let Some(first) = comps.next() else {
        return true;
    };
    for c in rel_path.components() {
        if matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return true;
        }
    }
    let first_lower = first.as_os_str().to_string_lossy().to_ascii_lowercase();
    if matches!(
        first_lower.as_str(),
        "sync" | "weaseltune_backups" | "build"
    ) || first_lower.ends_with(".userdb")
    {
        return true;
    }
    if let Some(fname) = rel_path.file_name().and_then(|n| n.to_str()) {
        let lf = fname.to_ascii_lowercase();
        if lf.ends_with(".custom.yaml")
            || lf == "custom_phrase.txt"
            || lf == "installation.yaml"
            || lf == "user.yaml"
            || lf == MANIFEST_FILE
        {
            return true;
        }
    }
    false
}

fn collect_files_under_dir(u_path: &Path, sub_rel: &str, out: &mut Vec<String>) {
    let target_dir = u_path.join(sub_rel);
    if !target_dir.is_dir() {
        return;
    }
    for entry in walkdir::WalkDir::new(&target_dir)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(rel) = entry.path().strip_prefix(u_path) {
                if !is_protected_user_rel_path(rel) {
                    out.push(normalize_rel_path(rel));
                }
            }
        }
    }
}

fn collect_fallback_files_for_untracked_schema(u_path: &Path, item_id: &str) -> Vec<String> {
    let mut files = Vec::new();
    match item_id {
        "wanxiang_grammar" => {
            if u_path.join("wanxiang-lts-zh-hans.gram").exists() {
                files.push("wanxiang-lts-zh-hans.gram".to_string());
            }
        }
        "qwen14b_grammar" => {
            if u_path.join("qwen14b-zh-hans.gram").exists() {
                files.push("qwen14b-zh-hans.gram".to_string());
            }
        }
        "qwen14b_dicts" => {
            for v in qwen_dict_variants() {
                let rel = format!("custom_dicts/{}.dict.yaml", v.id);
                if u_path.join(&rel).exists() {
                    files.push(rel);
                }
            }
        }
        "frost_cell_dicts" => {
            for v in frost_cell_dict_variants() {
                let rel = format!("custom_dicts/{}.dict.yaml", v.id);
                if u_path.join(&rel).exists() {
                    files.push(rel);
                }
            }
        }
        "rime_ice_harry" | "rime_ice_official" => {
            for f in &[
                "rime_ice.schema.yaml",
                "rime_ice.dict.yaml",
                "double_pinyin.schema.yaml",
                "double_pinyin_abc.schema.yaml",
                "double_pinyin_flypy.schema.yaml",
                "double_pinyin_jiajia.schema.yaml",
                "double_pinyin_mspy.schema.yaml",
                "double_pinyin_sogou.schema.yaml",
                "double_pinyin_ziguang.schema.yaml",
                "symbols_v.yaml",
                "symbols_caps_v.yaml",
            ] {
                if u_path.join(f).exists() {
                    files.push((*f).to_string());
                }
            }
            if item_id == "rime_ice_harry" {
                for f in &[
                    "ecdict.csv",
                    "cedict_1_0_ts_utf-8_mdbg.txt",
                    "lua/dict_comment_filter.lua",
                    "lua/dict_commit_processor.lua",
                    "lua/markdown_processor.lua",
                    "lua/markdown_translator.lua",
                ] {
                    if u_path.join(f).exists() {
                        files.push((*f).to_string());
                    }
                }
            }
            collect_files_under_dir(u_path, "cn_dicts", &mut files);
            collect_files_under_dir(u_path, "en_dicts", &mut files);
        }
        "wanxiang" => {
            if let Ok(entries) = fs::read_dir(u_path) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("wanxiang")
                        && (name.ends_with(".schema.yaml") || name.ends_with(".dict.yaml"))
                    {
                        files.push(name);
                    }
                }
            }
            collect_files_under_dir(u_path, "lua/wanxiang", &mut files);
            collect_files_under_dir(u_path, "dicts", &mut files);
        }
        "rime_mint" => {
            if let Ok(entries) = fs::read_dir(u_path) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if (name.starts_with("rime_mint") || name.starts_with("wubi98_mint"))
                        && (name.ends_with(".schema.yaml") || name.ends_with(".dict.yaml"))
                    {
                        files.push(name);
                    }
                }
            }
            collect_files_under_dir(u_path, "dicts", &mut files);
        }
        "rime_frost" => {
            if let Ok(entries) = fs::read_dir(u_path) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("rime_frost")
                        && (name.ends_with(".schema.yaml") || name.ends_with(".dict.yaml"))
                    {
                        files.push(name);
                    }
                }
            }
            collect_files_under_dir(u_path, "cn_dicts", &mut files);
            collect_files_under_dir(u_path, "cn_dicts_dazhu", &mut files);
            collect_files_under_dir(u_path, "cn_dicts_cell", &mut files);
        }
        "shi_emoji" => {
            collect_files_under_dir(u_path, "lua/shi_emoji", &mut files);
        }
        _ => {}
    }
    files
}

fn remove_files_and_prune_empty_dirs(
    u_path: &Path,
    rel_paths: &[String],
    keep_set: &HashSet<String>,
) -> usize {
    let mut removed = 0usize;
    let mut dirs_to_prune: Vec<PathBuf> = Vec::new();

    for raw in rel_paths {
        let rel = Path::new(raw);
        let norm = normalize_rel_path(rel);
        if norm.is_empty() || keep_set.contains(&norm) || is_protected_user_rel_path(rel) {
            continue;
        }
        let full = u_path.join(rel);
        if full.is_file() {
            if fs::remove_file(&full).is_ok() {
                removed += 1;
                if let Some(parent) = full.parent() {
                    if parent != u_path {
                        dirs_to_prune.push(parent.to_path_buf());
                    }
                }
            }
        }
    }

    // Prune deepest empty directories first, strictly staying inside u_path
    dirs_to_prune.sort_by(|a, b| b.components().count().cmp(&a.components().count()));
    dirs_to_prune.dedup();
    for dir in dirs_to_prune {
        let mut cur = dir;
        while cur != u_path && cur.starts_with(u_path) {
            if fs::remove_dir(&cur).is_err() {
                break;
            }
            match cur.parent() {
                Some(p) => cur = p.to_path_buf(),
                None => break,
            }
        }
    }

    removed
}

pub fn uninstall_item_files_internal(
    user_dir: &str,
    item_id: &str,
    manifest: &mut InstalledSchemaManifest,
) -> usize {
    let u_path = Path::new(user_dir);
    let candidate_files: Vec<String> = match manifest.records.remove(item_id) {
        Some(rec) if !rec.files.is_empty() => rec.files,
        _ => collect_fallback_files_for_untracked_schema(u_path, item_id),
    };

    // Protect any file still referenced by another remaining installed record
    let mut keep_set: HashSet<String> = HashSet::new();
    for rec in manifest.records.values() {
        for f in &rec.files {
            keep_set.insert(f.clone());
        }
    }

    let mut removed = remove_files_and_prune_empty_dirs(u_path, &candidate_files, &keep_set);

    // 同步清理已卸载方案/词典在 build/ 下对应的编译产物（绝不影响 *.userdb 与 *.gram）
    let mut stems_to_clean: HashSet<String> = HashSet::new();
    for rel in &candidate_files {
        if keep_set.contains(rel) {
            continue;
        }
        let norm = rel.replace('\\', "/");
        if let Some(fname) = norm.rsplit('/').next() {
            if let Some(stem) = fname.strip_suffix(".schema.yaml") {
                stems_to_clean.insert(stem.to_string());
            } else if let Some(stem) = fname.strip_suffix(".dict.yaml") {
                stems_to_clean.insert(stem.to_string());
            }
        }
    }

    // 卸载万象方案时，顺手清理 WeaselTune 自动生成的 wx_pack_*.dict.yaml 与对应 build/ 缓存
    if item_id == "wanxiang" {
        if let Ok(entries) = fs::read_dir(u_path) {
            for entry in entries.flatten() {
                if !entry.path().is_file() {
                    continue;
                }
                if let Some(fname) = entry.file_name().to_str() {
                    if fname.starts_with("wx_pack_") && fname.ends_with(".dict.yaml") {
                        if fs::remove_file(entry.path()).is_ok() {
                            removed += 1;
                        }
                        if let Some(stem) = fname.strip_suffix(".dict.yaml") {
                            stems_to_clean.insert(stem.to_string());
                        }
                    }
                }
            }
        }
    }

    let build_dir = u_path.join("build");
    if build_dir.exists() && !stems_to_clean.is_empty() {
        for stem in &stems_to_clean {
            for ext in &[".table.bin", ".prism.bin", ".reverse.bin", ".schema.yaml"] {
                let p = build_dir.join(format!("{}{}", stem, ext));
                if p.is_file() && fs::remove_file(&p).is_ok() {
                    removed += 1;
                }
            }
        }
    }

    // 万象卸载兜底清理 build/ 下任何遗留的 wanxiang* / wx_pack_* 编译缓存（保留用户词典与模型）
    if item_id == "wanxiang" && build_dir.exists() {
        if let Ok(entries) = fs::read_dir(&build_dir) {
            for entry in entries.flatten() {
                if !entry.path().is_file() {
                    continue;
                }
                if let Some(fname) = entry.file_name().to_str() {
                    if fname.starts_with("wanxiang") || fname.starts_with("wx_pack_") {
                        if fs::remove_file(entry.path()).is_ok() {
                            removed += 1;
                        }
                    }
                }
            }
        }
    }

    removed
}

pub async fn uninstall_schema(
    user_dir: &str,
    item_id: &str,
    auto_deploy: bool,
) -> Result<SchemaUninstallResult, String> {
    let item_meta = base_catalog()
        .into_iter()
        .find(|i| i.id == item_id)
        .ok_or_else(|| format!("未找到方案项: {}", item_id))?;

    let backup_id = backup::create_snapshot(user_dir, Some(&format!("before_uninstall_{}", item_id)))
        .ok();

    // 卸载前先静默暂停 WeaselServer，释放 lunar.db / *.gram 等内存映射句柄
    let paused_server = tauri::async_runtime::spawn_blocking(deployer::stop_weasel_server)
        .await
        .unwrap_or(false);

    let mut manifest = load_manifest(user_dir);
    let removed_files = uninstall_item_files_internal(user_dir, item_id, &mut manifest);
    let _ = save_manifest(user_dir, &manifest);
    if item_meta.kind == "schema" {
        let _ = crate::patcher::repair_default_schema_list(user_dir);
    }

    let deploy_message = if auto_deploy && (item_meta.kind == "schema" || item_meta.kind == "plugin") {
        tauri::async_runtime::spawn_blocking(|| deployer::trigger_deploy(None))
            .await
            .ok()
            .map(|r| r.message)
    } else {
        if paused_server {
            let _ = tauri::async_runtime::spawn_blocking(deployer::start_weasel_server).await;
        }
        None
    };

    let msg = format!(
        "已卸载 {}，清理 {} 个方案文件（您的自定义配置 .custom.yaml 与短语均已保留）",
        item_meta.name, removed_files
    );

    Ok(SchemaUninstallResult {
        success: true,
        item_id: item_id.to_string(),
        removed_files,
        backup_id,
        deploy_message,
        message: msg,
    })
}

fn replace_file_safely(staging: &Path, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        if fs::remove_file(dest).is_err() {
            // Windows 上若目标文件被内存映射（os error 1224），直接删除/截断会失败，
            // 但将其重命名移走后再替换通常可以成功
            let old_backup = dest.with_file_name(format!(
                "{}.wt_old_{}",
                dest.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
                Utc::now().timestamp_millis()
            ));
            fs::rename(dest, &old_backup).map_err(|e| {
                format!(
                    "目标文件 {} 正在被小狼毫或其它程序占用，无法替换: {e}",
                    dest.display()
                )
            })?;
            if let Err(e) = fs::rename(staging, dest) {
                let _ = fs::rename(&old_backup, dest);
                return Err(format!("替换文件 {} 失败: {e}", dest.display()));
            }
            let _ = fs::remove_file(&old_backup);
            return Ok(());
        }
    }
    fs::rename(staging, dest).map_err(|e| format!("替换文件 {} 失败: {e}", dest.display()))
}

pub fn decompress_gzip_file(src_gz: &Path, dest_path: &Path) -> Result<(), String> {
    let in_file = fs::File::open(src_gz).map_err(|e| format!("打开 gzip 压缩文件失败: {e}"))?;
    let mut decoder = flate2::read::GzDecoder::new(in_file);
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建目标目录 {} 失败: {e}", parent.display()))?;
    }
    let staging = dest_path.with_extension("downloading");
    let mut out = fs::File::create(&staging).map_err(|e| format!("创建临时解压文件失败: {e}"))?;
    std::io::copy(&mut decoder, &mut out).map_err(|e| {
        let _ = fs::remove_file(&staging);
        format!("gzip 解压失败: {e}")
    })?;
    out.flush().map_err(|e| {
        let _ = fs::remove_file(&staging);
        format!("刷新解压文件失败: {e}")
    })?;
    drop(out);
    replace_file_safely(&staging, dest_path)
}

pub fn extract_zip_safely(zip_path: &Path, dest_dir: &Path) -> Result<(Vec<String>, usize), String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("打开压缩包失败: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("压缩包格式无效或已损坏: {e}"))?;

    let wrapper = detect_single_wrapper_dir(&mut archive);
    let mut extracted_files: Vec<String> = Vec::new();
    let mut skipped_user_files = 0usize;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("读取压缩包条目失败: {e}"))?;
        let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            // Skip unsafe path traversal entries
            continue;
        };

        let rel_path: PathBuf = if let Some(ref w) = wrapper {
            match enclosed.strip_prefix(w) {
                Ok(stripped) => stripped.to_path_buf(),
                Err(_) => continue,
            }
        } else {
            enclosed
        };

        if rel_path.as_os_str().is_empty() || should_skip_repo_meta(&rel_path) {
            continue;
        }

        let target = dest_dir.join(&rel_path);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&target);
            continue;
        }

        if should_preserve_user_file(&rel_path, &target) {
            skipped_user_files += 1;
            continue;
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建目录 {} 失败: {e}", parent.display()))?;
        }

        let staging = target.with_file_name(format!(
            "{}.wt_tmp",
            target.file_name().and_then(|n| n.to_str()).unwrap_or("entry")
        ));
        let mut out_file = fs::File::create(&staging)
            .map_err(|e| format!("写入临时文件 {} 失败: {e}", staging.display()))?;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = entry
                .read(&mut buf)
                .map_err(|e| format!("解压读取失败: {e}"))?;
            if n == 0 {
                break;
            }
            out_file
                .write_all(&buf[..n])
                .map_err(|e| {
                    let _ = fs::remove_file(&staging);
                    format!("解压写入失败: {e}")
                })?;
        }
        out_file.flush().map_err(|e| {
            let _ = fs::remove_file(&staging);
            format!("刷新临时文件失败: {e}")
        })?;
        drop(out_file);
        if let Err(e) = replace_file_safely(&staging, &target) {
            let _ = fs::remove_file(&staging);
            return Err(e);
        }
        extracted_files.push(normalize_rel_path(&rel_path));
    }

    Ok((extracted_files, skipped_user_files))
}

/// 专门解压诗Emoji插件 ZIP：仅提取 `lua/shi_emoji/` 下的文件（兼容运行时包与源码包 `rime/lua/shi_emoji/`），
/// 避免把 README/示例补丁等杂项散落到 Rime 用户目录中
pub fn extract_shi_emoji_zip(zip_path: &Path, dest_dir: &Path) -> Result<(Vec<String>, usize), String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("打开压缩包失败: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("压缩包格式无效或已损坏: {e}"))?;

    let mut extracted_files: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("读取压缩包条目失败: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let norm = normalize_rel_path(&enclosed);
        let rel_after_marker = if let Some(rest) = norm.strip_prefix("lua/shi_emoji/") {
            Some(rest)
        } else if let Some(pos) = norm.find("/lua/shi_emoji/") {
            Some(&norm[pos + "/lua/shi_emoji/".len()..])
        } else {
            None
        };
        let Some(sub_rel) = rel_after_marker else {
            continue;
        };
        if sub_rel.is_empty() || sub_rel.starts_with('.') {
            continue;
        }

        let target_rel = PathBuf::from("lua").join("shi_emoji").join(sub_rel);
        let target = dest_dir.join(&target_rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建目录 {} 失败: {e}", parent.display()))?;
        }
        let staging = target.with_file_name(format!(
            "{}.wt_tmp",
            target.file_name().and_then(|n| n.to_str()).unwrap_or("entry")
        ));
        let mut out_file = fs::File::create(&staging)
            .map_err(|e| format!("写入临时文件 {} 失败: {e}", staging.display()))?;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = entry
                .read(&mut buf)
                .map_err(|e| format!("解压读取失败: {e}"))?;
            if n == 0 {
                break;
            }
            out_file.write_all(&buf[..n]).map_err(|e| {
                let _ = fs::remove_file(&staging);
                format!("解压写入失败: {e}")
            })?;
        }
        out_file.flush().map_err(|e| {
            let _ = fs::remove_file(&staging);
            format!("刷新临时文件失败: {e}")
        })?;
        drop(out_file);
        if let Err(e) = replace_file_safely(&staging, &target) {
            let _ = fs::remove_file(&staging);
            return Err(e);
        }
        extracted_files.push(normalize_rel_path(&target_rel));
    }

    if extracted_files.is_empty() {
        return Err("压缩包内未找到 lua/shi_emoji/ 目录，请确认下载包格式".to_string());
    }
    Ok((extracted_files, 0))
}

fn emit_progress(app: &AppHandle, progress: SchemaInstallProgress) {
    let _ = app.emit("schema-install-progress", progress);
}

pub async fn install_or_update(
    app: &AppHandle,
    user_dir: &str,
    item_id: &str,
    variant_id: Option<String>,
    mirror_prefix: Option<String>,
    auto_deploy: bool,
    clean_others: bool,
) -> Result<SchemaInstallResult, String> {
    let u_path = Path::new(user_dir);
    if !u_path.exists() {
        fs::create_dir_all(u_path).map_err(|e| format!("无法创建 Rime 用户目录: {e}"))?;
    }

    let item_meta = base_catalog()
        .into_iter()
        .find(|i| i.id == item_id)
        .ok_or_else(|| format!("未找到方案项: {}", item_id))?;

    let effective_variant = variant_id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| item_meta.default_variant.clone());

    emit_progress(
        app,
        SchemaInstallProgress {
            item_id: item_id.to_string(),
            stage: "backing_up".to_string(),
            downloaded_bytes: 0,
            total_bytes: None,
            percent: None,
            message: "正在解析版本信息并创建安装前备份...".to_string(),
        },
    );

    let backup_id = backup::create_snapshot(user_dir, Some(&format!("before_install_{}", item_id)))
        .ok();

    let client = build_http_client()?;
    let remote = match resolve_remote_info(&client, item_id, Some(&effective_variant)).await {
        Ok(info) => info,
        Err(err) => {
            // Fall back to static default URL when available so users can still install even if GitHub API is rate-limited
            let fallback_url = item_meta.download_url.clone().or_else(|| {
                if item_id == "qwen14b_dicts" {
                    qwen_dict_variants()
                        .into_iter()
                        .find(|v| v.id == effective_variant)
                        .map(|v| {
                            format!(
                                "https://github.com/mizorewww/rime-qwen-freq/releases/latest/download/{}",
                                v.asset_name
                            )
                        })
                } else if item_id == "frost_cell_dicts" {
                    frost_cell_dict_variants()
                        .into_iter()
                        .find(|v| v.id == effective_variant)
                        .map(|v| {
                            format!(
                                "https://raw.githubusercontent.com/gaboolic/rime-frost/master/cn_dicts_cell/{}",
                                v.asset_name
                            )
                        })
                } else {
                    None
                }
            });
            if let Some(static_url) = fallback_url {
                ResolvedRemoteInfo {
                    version: effective_variant.clone(),
                    updated_at: Utc::now().to_rfc3339(),
                    notes: Some(format!("API 受限，使用直链下载 ({})", err)),
                    download_url: static_url,
                    asset_size_bytes: None,
                }
            } else {
                emit_progress(
                    app,
                    SchemaInstallProgress {
                        item_id: item_id.to_string(),
                        stage: "error".to_string(),
                        downloaded_bytes: 0,
                        total_bytes: None,
                        percent: None,
                        message: err.clone(),
                    },
                );
                return Err(err);
            }
        }
    };

    let final_url = apply_mirror_url(&remote.download_url, mirror_prefix.as_deref());

    emit_progress(
        app,
        SchemaInstallProgress {
            item_id: item_id.to_string(),
            stage: "downloading".to_string(),
            downloaded_bytes: 0,
            total_bytes: remote.asset_size_bytes,
            percent: Some(0),
            message: "正在连接下载服务器...".to_string(),
        },
    );

    let resp = client
        .get(&final_url)
        .send()
        .await
        .map_err(|e| format!("下载请求失败: {e}"))?;

    if !resp.status().is_success() {
        let msg = format!("下载失败: HTTP {} ({})", resp.status().as_u16(), final_url);
        emit_progress(
            app,
            SchemaInstallProgress {
                item_id: item_id.to_string(),
                stage: "error".to_string(),
                downloaded_bytes: 0,
                total_bytes: None,
                percent: None,
                message: msg.clone(),
            },
        );
        return Err(msg);
    }

    let total_bytes = resp.content_length().or(remote.asset_size_bytes);
    let temp_download_path = std::env::temp_dir().join(format!(
        "weaseltune_dl_{}_{}.tmp",
        item_id,
        Utc::now().timestamp_millis()
    ));

    let mut out = fs::File::create(&temp_download_path)
        .map_err(|e| format!("创建临时下载文件失败: {e}"))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_emit = std::time::Instant::now();

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| {
            let _ = fs::remove_file(&temp_download_path);
            format!("下载流中断: {e}")
        })?;
        out.write_all(&chunk).map_err(|e| {
            let _ = fs::remove_file(&temp_download_path);
            format!("写入临时文件失败: {e}")
        })?;
        downloaded += chunk.len() as u64;

        if last_emit.elapsed().as_millis() >= 180 {
            let pct = total_bytes.and_then(|t| {
                if t > 0 {
                    Some(((downloaded.saturating_mul(100)) / t).min(100) as u8)
                } else {
                    None
                }
            });
            emit_progress(
                app,
                SchemaInstallProgress {
                    item_id: item_id.to_string(),
                    stage: "downloading".to_string(),
                    downloaded_bytes: downloaded,
                    total_bytes,
                    percent: pct,
                    message: format!(
                        "正在下载 {:.1} MB{}",
                        downloaded as f64 / (1024.0 * 1024.0),
                        total_bytes
                            .map(|t| format!(" / {:.1} MB", t as f64 / (1024.0 * 1024.0)))
                            .unwrap_or_default()
                    ),
                },
            );
            last_emit = std::time::Instant::now();
        }
    }
    out.flush()
        .map_err(|e| format!("刷新临时下载文件失败: {e}"))?;
    drop(out);

    if downloaded == 0 {
        let _ = fs::remove_file(&temp_download_path);
        return Err("下载到的文件为空，请检查网络或切换下载镜像".to_string());
    }

    let mut manifest = load_manifest(user_dir);
    let mut cleaned_old_files = 0usize;

    // 解压/覆盖文件前静默暂停 WeaselServer，释放 lua/lunar.db 与 *.gram 等内存映射文件锁（避免 Windows os error 1224）
    let paused_server = tauri::async_runtime::spawn_blocking(deployer::stop_weasel_server)
        .await
        .unwrap_or(false);
    let mut resume_guard = deployer::WeaselServerResumeGuard::new(paused_server);

    // 干净安装模式：在解压新方案前自动清理其它已安装拼音方案的文件（保留语言模型与所有用户自定义配置）
    if clean_others && item_meta.kind == "schema" {
        let other_schema_ids: Vec<String> = base_catalog()
            .into_iter()
            .filter(|i| i.kind == "schema" && i.id != item_id)
            .filter(|i| manifest.records.contains_key(&i.id) || detect_local_presence(user_dir, &i.id))
            .map(|i| i.id)
            .collect();

        if !other_schema_ids.is_empty() {
            emit_progress(
                app,
                SchemaInstallProgress {
                    item_id: item_id.to_string(),
                    stage: "extracting".to_string(),
                    downloaded_bytes: downloaded,
                    total_bytes,
                    percent: Some(100),
                    message: "正在清理旧方案文件（保留您的 .custom.yaml 与自定义短语）...".to_string(),
                },
            );
            for other_id in other_schema_ids {
                cleaned_old_files += uninstall_item_files_internal(user_dir, &other_id, &mut manifest);
            }
        }
    }

    let previous_files: Vec<String> = manifest
        .records
        .get(item_id)
        .map(|r| r.files.clone())
        .unwrap_or_default();

    let (extracted_file_list, skipped_user_files) = if item_meta.kind == "grammar" {
        emit_progress(
            app,
            SchemaInstallProgress {
                item_id: item_id.to_string(),
                stage: "extracting".to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent: Some(100),
                message: if item_id == "qwen14b_grammar" {
                    "正在解压并写入 Qwen3-14B 语言模型到用户目录...".to_string()
                } else {
                    "正在写入语言模型文件到用户目录...".to_string()
                },
            },
        );
        let gram_filename = if item_id == "qwen14b_grammar" {
            "qwen14b-zh-hans.gram"
        } else {
            "wanxiang-lts-zh-hans.gram"
        };
        let dest_gram = u_path.join(gram_filename);
        if remote.download_url.ends_with(".gz") {
            let temp_clone = temp_download_path.clone();
            let dest_clone = dest_gram.clone();
            let res = tauri::async_runtime::spawn_blocking(move || {
                decompress_gzip_file(&temp_clone, &dest_clone)
            })
            .await
            .map_err(|e| format!("解压线程异常: {e}"))?;
            let _ = fs::remove_file(&temp_download_path);
            res?;
        } else {
            let staging_gram = u_path.join(format!("{}.downloading", gram_filename));
            // Copy across drives safely (temp_dir may be on another volume than user_dir)
            fs::copy(&temp_download_path, &staging_gram)
                .map_err(|e| format!("复制模型文件失败: {e}"))?;
            let _ = fs::remove_file(&temp_download_path);
            if dest_gram.exists() {
                let _ = fs::remove_file(&dest_gram);
            }
            fs::rename(&staging_gram, &dest_gram)
                .map_err(|e| format!("替换语言模型文件失败: {e}"))?;
        }
        (vec![gram_filename.to_string()], 0usize)
    } else if item_meta.kind == "dict" {
        emit_progress(
            app,
            SchemaInstallProgress {
                item_id: item_id.to_string(),
                stage: "extracting".to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent: Some(100),
                message: format!("正在写入扩展词库至 custom_dicts/{}.dict.yaml...", effective_variant),
            },
        );
        let rel_dict = format!("custom_dicts/{}.dict.yaml", effective_variant);
        let dest_dict = u_path.join(&rel_dict);
        if remote.download_url.ends_with(".gz") {
            let temp_clone = temp_download_path.clone();
            let dest_clone = dest_dict.clone();
            let res = tauri::async_runtime::spawn_blocking(move || {
                decompress_gzip_file(&temp_clone, &dest_clone)
            })
            .await
            .map_err(|e| format!("解压线程异常: {e}"))?;
            let _ = fs::remove_file(&temp_download_path);
            res?;
        } else {
            if let Some(parent) = dest_dict.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("创建词库目录失败: {e}"))?;
            }
            let staging = dest_dict.with_extension("downloading");
            fs::copy(&temp_download_path, &staging)
                .map_err(|e| format!("复制词库文件失败: {e}"))?;
            let _ = fs::remove_file(&temp_download_path);
            if dest_dict.exists() {
                let _ = fs::remove_file(&dest_dict);
            }
            fs::rename(&staging, &dest_dict)
                .map_err(|e| format!("替换词库文件失败: {e}"))?;
        }
        // 保留已下载的其它同类扩展词库记录，支持按需累加安装多个词库
        let mut merged = previous_files.clone();
        if !merged.contains(&rel_dict) {
            merged.push(rel_dict);
        }
        (merged, 0usize)
    } else if item_id == "shi_emoji" {
        emit_progress(
            app,
            SchemaInstallProgress {
                item_id: item_id.to_string(),
                stage: "extracting".to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent: Some(100),
                message: "正在安全解压诗Emoji插件至 lua/shi_emoji/ ...".to_string(),
            },
        );
        let temp_clone = temp_download_path.clone();
        let dest_clone = u_path.to_path_buf();
        let res = tauri::async_runtime::spawn_blocking(move || extract_shi_emoji_zip(&temp_clone, &dest_clone))
            .await
            .map_err(|e| format!("解压线程异常: {e}"))?;
        let _ = fs::remove_file(&temp_download_path);
        res?
    } else {
        emit_progress(
            app,
            SchemaInstallProgress {
                item_id: item_id.to_string(),
                stage: "extracting".to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent: Some(100),
                message: "正在安全解压至 Rime 用户目录（自动保留 .custom.yaml 与用户短语）...".to_string(),
            },
        );
        let temp_clone = temp_download_path.clone();
        let dest_clone = u_path.to_path_buf();
        let res = tauri::async_runtime::spawn_blocking(move || extract_zip_safely(&temp_clone, &dest_clone))
            .await
            .map_err(|e| format!("解压线程异常: {e}"))?;
        let _ = fs::remove_file(&temp_download_path);
        res?
    };

    // Update manifest (handle mutually exclusive rime_ice editions)
    if item_id == "rime_ice_harry" {
        manifest.records.remove("rime_ice_official");
    } else if item_id == "rime_ice_official" {
        manifest.records.remove("rime_ice_harry");
    }

    // 清理同一方案更新后已废弃的旧文件
    if !previous_files.is_empty() {
        let mut keep_set: HashSet<String> = extracted_file_list.iter().cloned().collect();
        for (k, rec) in &manifest.records {
            if k != item_id {
                for f in &rec.files {
                    keep_set.insert(f.clone());
                }
            }
        }
        cleaned_old_files += remove_files_and_prune_empty_dirs(u_path, &previous_files, &keep_set);
    }

    let mut variant_versions = manifest
        .records
        .get(item_id)
        .map(|r| r.variant_versions.clone())
        .unwrap_or_default();
    variant_versions.insert(effective_variant.clone(), remote.version.clone());

    let extracted_files = extracted_file_list.len();
    manifest.records.insert(
        item_id.to_string(),
        InstalledSchemaRecord {
            id: item_id.to_string(),
            variant: effective_variant.clone(),
            version: remote.version.clone(),
            updated_at: remote.updated_at.clone(),
            installed_at: Utc::now().to_rfc3339(),
            source_url: remote.download_url.clone(),
            files: extracted_file_list,
            variant_versions,
        },
    );
    let _ = save_manifest(user_dir, &manifest);

    // 安装或干净切换方案后，立即修复 default.custom.yaml 的 schema_list（清除已删除的旧方案，避免部署报 missing input schema / schema list not defined）
    if item_meta.kind == "schema" {
        let _ = crate::patcher::repair_default_schema_list(user_dir);
    }

    let deploy_message = if auto_deploy {
        emit_progress(
            app,
            SchemaInstallProgress {
                item_id: item_id.to_string(),
                stage: "deploying".to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                percent: Some(100),
                message: "正在重新部署小狼毫使新方案生效...".to_string(),
            },
        );
        let deploy_res = tauri::async_runtime::spawn_blocking(|| deployer::trigger_deploy(None))
            .await
            .ok();
        if deploy_res.as_ref().map(|r| r.success).unwrap_or(false) {
            // trigger_deploy 成功时内部已自动拉起 WeaselServer
            resume_guard.disarm();
        }
        drop(resume_guard);
        deploy_res.map(|r| r.message)
    } else {
        drop(resume_guard);
        None
    };

    let done_msg = if item_meta.kind == "grammar" {
        format!("{} 已成功安装到用户目录 ({})", item_meta.name, remote.version)
    } else if item_meta.kind == "dict" {
        format!(
            "已下载并解压扩展词库 custom_dicts/{}.dict.yaml ({})，可在「拼音方案与词库 → 自定义外挂词库」中勾选挂载",
            effective_variant, remote.version
        )
    } else if item_meta.kind == "plugin" {
        format!(
            "已成功安装 {} ({}) 至 lua/shi_emoji/（{} 个文件），请前往「拼音方案与词库 → 诗Emoji 插件」中开启并保存部署",
            item_meta.name, remote.version, extracted_files
        )
    } else {
        let mut extras = Vec::new();
        if cleaned_old_files > 0 {
            extras.push(format!("清理 {} 个旧方案文件", cleaned_old_files));
        }
        if skipped_user_files > 0 {
            extras.push(format!("保留 {} 个用户自定义文件", skipped_user_files));
        }
        format!(
            "已成功安装 {} ({})，解压 {} 个文件{}",
            item_meta.name,
            remote.version,
            extracted_files,
            if extras.is_empty() {
                String::new()
            } else {
                format!("（{}）", extras.join("，"))
            }
        )
    };

    emit_progress(
        app,
        SchemaInstallProgress {
            item_id: item_id.to_string(),
            stage: "done".to_string(),
            downloaded_bytes: downloaded,
            total_bytes,
            percent: Some(100),
            message: done_msg.clone(),
        },
    );

    Ok(SchemaInstallResult {
        success: true,
        item_id: item_id.to_string(),
        version: remote.version,
        variant: effective_variant,
        extracted_files,
        skipped_user_files,
        cleaned_old_files,
        backup_id,
        deploy_message,
        message: done_msg,
    })
}
