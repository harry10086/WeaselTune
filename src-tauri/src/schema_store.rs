use chrono::Utc;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Emitter};

use crate::{backup, deployer};

const MANIFEST_FILE: &str = "weaseltune_installed_schemas.json";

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

fn base_catalog() -> Vec<SchemaStoreItem> {
    vec![
        SchemaStoreItem {
            id: "rime_ice_harry".to_string(),
            name: "雾凇拼音 · Harry 修改版".to_string(),
            subtitle: "harry10086/rime-ice".to_string(),
            description: "基于雾凇拼音深度增强，内置中英双向词典释义（dict_comment）与 Markdown 语法词典，开箱即用。".to_string(),
            repo: "harry10086/rime-ice".to_string(),
            repo_url: "https://github.com/harry10086/rime-ice".to_string(),
            kind: "schema".to_string(),
            tags: vec!["推荐".to_string(), "中英互译".to_string(), "Markdown词典".to_string(), "全拼/双拼".to_string()],
            variants: vec![],
            default_variant: "main".to_string(),
            installed: false,
            detected_locally: false,
            installed_version: None,
            installed_variant: None,
            installed_updated_at: None,
            installed_at: None,
            installed_file_count: 0,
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
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: Some("https://github.com/amzxyz/RIME-LMDG/releases/download/LTS/wanxiang-lts-zh-hans.gram".to_string()),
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
            latest_version: None,
            latest_updated_at: None,
            latest_notes: None,
            download_url: None,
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
        "rime_mint" => {
            base.join("rime_mint.schema.yaml").exists()
                || base.join("rime_mint_flypy.schema.yaml").exists()
        }
        "rime_frost" => {
            base.join("rime_frost.schema.yaml").exists()
                || base.join("rime_frost_double_pinyin.schema.yaml").exists()
        }
        _ => false,
    }
}

pub fn get_catalog_with_local_state(user_dir: &str) -> Vec<SchemaStoreItem> {
    let manifest = load_manifest(user_dir);
    let mut items = base_catalog();
    for item in &mut items {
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
    let resp = client
        .get(url)
        .header("Accept", "application/vnd.github.v3+json")
        .send()
        .await
        .map_err(|e| format!("请求 GitHub 失败: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        if status.as_u16() == 403 {
            return Err("GitHub API 触发频率限制 (HTTP 403)，请稍后再试".to_string());
        }
        return Err(format!("GitHub API 返回 HTTP {}", status.as_u16()));
    }

    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("解析 GitHub 响应失败: {e}"))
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
            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/amzxyz/rime-wanxiang/releases/latest",
            )
            .await?;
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
            let variants = wanxiang_variants();
            let chosen_variant = variant_id
                .and_then(|vid| variants.iter().find(|x| x.id == vid))
                .unwrap_or(&variants[0]);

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

            let v = fetch_github_json(
                client,
                "https://api.github.com/repos/gaboolic/rime-frost/commits/master",
            )
            .await?;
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

        async move {
            match resolve_remote_info(&client, &item.id, chosen_var.as_deref()).await {
                Ok(info) => {
                    item.has_update = compute_has_update(
                        item.installed_version.as_deref(),
                        item.installed_updated_at.as_deref(),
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

    remove_files_and_prune_empty_dirs(u_path, &candidate_files, &keep_set)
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

    let mut manifest = load_manifest(user_dir);
    let removed_files = uninstall_item_files_internal(user_dir, item_id, &mut manifest);
    let _ = save_manifest(user_dir, &manifest);

    let deploy_message = if auto_deploy && item_meta.kind != "grammar" {
        tauri::async_runtime::spawn_blocking(|| deployer::trigger_deploy(None))
            .await
            .ok()
            .map(|r| r.message)
    } else {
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

        let mut out_file = fs::File::create(&target)
            .map_err(|e| format!("写入文件 {} 失败: {e}", target.display()))?;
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
                .map_err(|e| format!("解压写入失败: {e}"))?;
        }
        extracted_files.push(normalize_rel_path(&rel_path));
    }

    Ok((extracted_files, skipped_user_files))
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
            if let Some(static_url) = item_meta.download_url.clone() {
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
                message: "正在写入语言模型文件到用户目录...".to_string(),
            },
        );
        let dest_gram = u_path.join("wanxiang-lts-zh-hans.gram");
        let staging_gram = u_path.join("wanxiang-lts-zh-hans.gram.downloading");
        // Copy across drives safely (temp_dir may be on another volume than user_dir)
        fs::copy(&temp_download_path, &staging_gram)
            .map_err(|e| format!("复制模型文件失败: {e}"))?;
        let _ = fs::remove_file(&temp_download_path);
        if dest_gram.exists() {
            let _ = fs::remove_file(&dest_gram);
        }
        fs::rename(&staging_gram, &dest_gram)
            .map_err(|e| format!("替换语言模型文件失败: {e}"))?;
        (vec!["wanxiang-lts-zh-hans.gram".to_string()], 0usize)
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
        },
    );
    let _ = save_manifest(user_dir, &manifest);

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
        deploy_res.map(|r| r.message)
    } else {
        None
    };

    let done_msg = if item_meta.kind == "grammar" {
        format!("语言模型已成功安装到用户目录 ({})", remote.version)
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
