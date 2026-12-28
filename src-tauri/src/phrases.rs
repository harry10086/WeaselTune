use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CustomPhraseItem {
    pub id: String,
    pub text: String,
    pub code: String,
    pub weight: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PhraseFileInfo {
    pub file_name: String,
    pub exists: bool,
    pub phrase_count: usize,
    pub is_recommended: bool,
    pub description: String,
}

/// 判断一个方案是否为双拼方案（通过方案 ID、方案名称或引用的自定义短语配置判断）
pub fn is_schema_double_pinyin(schema_id: &str, user_dir: &str) -> bool {
    let lower_id = schema_id.to_lowercase();
    // 1. 常见双拼 ID 命名特征
    if lower_id.contains("double_pinyin")
        || lower_id.contains("flypy")
        || lower_id.contains("zrm")
        || lower_id.contains("mspy")
        || lower_id.contains("sogou")
        || lower_id.contains("ziguang")
        || lower_id.contains("jiajia")
        || lower_id.contains("shouchen")
    {
        return true;
    }

    // 2. 检查对应 schema.yaml 文件内容
    let schema_file = Path::new(user_dir).join(format!("{}.schema.yaml", schema_id));
    if schema_file.exists() {
        if let Ok(content) = fs::read_to_string(&schema_file) {
            // 如果方案中显式挂载了 custom_phrase_double
            if content.contains("custom_phrase_double") {
                return true;
            }
            // 检查 schema 名称是否含“双拼”
            if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
                if let Some(name) = val.get("schema").and_then(|s| s.get("name")).and_then(|n| n.as_str()) {
                    if name.contains("双拼") {
                        return true;
                    }
                }
            }
        }
    }

    false
}

/// 智能推荐当前方案应使用的自定义短语文件名
pub fn get_recommended_phrase_file(user_dir: &str, active_schema_id: &str) -> String {
    let is_double = is_schema_double_pinyin(active_schema_id, user_dir);
    if is_double {
        "custom_phrase_double.txt".to_string()
    } else {
        // 如果当前方案不是双拼，但磁盘上只有 custom_phrase_double.txt 且没有 custom_phrase.txt
        let u_path = Path::new(user_dir);
        if !u_path.join("custom_phrase.txt").exists() && u_path.join("custom_phrase_double.txt").exists() {
            "custom_phrase_double.txt".to_string()
        } else {
            "custom_phrase.txt".to_string()
        }
    }
}

/// 解析文本内容为 CustomPhraseItem 列表与头部注释
pub fn parse_phrase_content(content: &str) -> (Vec<CustomPhraseItem>, Vec<String>) {
    let mut items = Vec::new();
    let mut header_comments = Vec::new();
    let mut idx = 0;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            header_comments.push(line.to_string());
            continue;
        }

        // Tab 分隔，格式通常为：词条\t编码\t权重
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() >= 2 {
            let text = parts[0].trim().to_string();
            let code = parts[1].trim().to_string();
            let weight = if parts.len() >= 3 {
                parts[2].trim().parse::<i32>().ok()
            } else {
                None
            };

            idx += 1;
            items.push(CustomPhraseItem {
                id: format!("phrase_{}", idx),
                text,
                code,
                weight,
            });
        }
    }

    (items, header_comments)
}

/// 跳过 Rime `.dict.yaml` 的 YAML 头部（直到 `...` 单独一行）
fn strip_dict_yaml_header(content: &str) -> (&str, Vec<String>) {
    let mut header_lines = Vec::new();
    let mut offset = 0usize;
    let mut found_end = false;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim();
        header_lines.push(line.trim_end_matches(&['\r', '\n'][..]).to_string());
        offset += line.len();
        if trimmed == "..." {
            found_end = true;
            break;
        }
    }
    if found_end {
        (&content[offset..], header_lines)
    } else {
        (content, Vec::new())
    }
}

/// 统计某个短语文件内的有效词条数量（自动兼容 `.dict.yaml` 头部）
pub fn count_phrase_file_lines(path: &Path) -> usize {
    if !path.exists() {
        return 0;
    }
    if let Ok(content) = fs::read_to_string(path) {
        let is_dict_yaml = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.ends_with(".dict.yaml"))
            .unwrap_or(false);
        let body = if is_dict_yaml {
            strip_dict_yaml_header(&content).0
        } else {
            &content
        };
        body
            .lines()
            .filter(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with('#') && t.contains('\t')
            })
            .count()
    } else {
        0
    }
}

/// 获取全拼与双拼短语文件的状态汇总（万象方案且无 custom_phrase.txt 时回退识别 custom_phrase.dict.yaml）
pub fn list_phrase_files_info(user_dir: &str, active_schema_id: &str) -> Vec<PhraseFileInfo> {
    let recommended = get_recommended_phrase_file(user_dir, active_schema_id);
    let u_path = Path::new(user_dir);

    let double_path = u_path.join("custom_phrase_double.txt");
    let single_path = u_path.join("custom_phrase.txt");
    let dict_yaml_path = u_path.join("custom_phrase.dict.yaml");
    let is_wanxiang = active_schema_id.to_lowercase().contains("wanxiang");

    let mut list = vec![
        PhraseFileInfo {
            file_name: "custom_phrase.txt".to_string(),
            exists: single_path.exists(),
            phrase_count: count_phrase_file_lines(&single_path),
            is_recommended: recommended == "custom_phrase.txt",
            description: "全拼自定义短语（适用于雾凇全拼、白霜全拼、薄荷全拼等全拼输入方案）".to_string(),
        },
        PhraseFileInfo {
            file_name: "custom_phrase_double.txt".to_string(),
            exists: double_path.exists(),
            phrase_count: count_phrase_file_lines(&double_path),
            is_recommended: recommended == "custom_phrase_double.txt",
            description: "双拼专用自定义短语（适用于小鹤双拼、自然码双拼、微软双拼等双拼方案）".to_string(),
        },
    ];
    if is_wanxiang || dict_yaml_path.exists() {
        list.push(PhraseFileInfo {
            file_name: "custom_phrase.dict.yaml".to_string(),
            exists: dict_yaml_path.exists(),
            phrase_count: count_phrase_file_lines(&dict_yaml_path),
            is_recommended: is_wanxiang && !single_path.exists() && dict_yaml_path.exists(),
            description: "万象拼音自定义短语词典（YAML 格式，由 custom_phrase.txt 同步生成）".to_string(),
        });
    }
    list
}

/// 读取指定或智能推荐的自定义短语文件，返回 (条目, 注释, 实际使用的文件名)
pub fn read_custom_phrases(
    user_dir: &str,
    target_file: Option<&str>,
    active_schema_id: Option<&str>,
) -> (Vec<CustomPhraseItem>, Vec<String>, String) {
    let schema_id = active_schema_id.unwrap_or("");
    let is_wanxiang = schema_id.to_lowercase().contains("wanxiang");
    let file_name = if let Some(f) = target_file {
        if !f.trim().is_empty() {
            f.trim().to_string()
        } else {
            get_recommended_phrase_file(user_dir, schema_id)
        }
    } else {
        get_recommended_phrase_file(user_dir, schema_id)
    };

    let u_path = Path::new(user_dir);
    let mut actual_name = file_name.clone();
    let mut p = u_path.join(&actual_name);
    // 万象方案下若 custom_phrase.txt 不存在，自动回退读取 custom_phrase.dict.yaml
    if !p.exists() && is_wanxiang && actual_name == "custom_phrase.txt" {
        let dict_p = u_path.join("custom_phrase.dict.yaml");
        if dict_p.exists() {
            actual_name = "custom_phrase.dict.yaml".to_string();
            p = dict_p;
        }
    }
    if !p.exists() {
        return (Vec::new(), Vec::new(), actual_name);
    }

    if let Ok(content) = fs::read_to_string(&p) {
        if actual_name.ends_with(".dict.yaml") {
            let (body, header) = strip_dict_yaml_header(&content);
            let (items, mut comments) = parse_phrase_content(body);
            let mut merged = header;
            merged.append(&mut comments);
            (items, merged, actual_name)
        } else {
            let (items, comments) = parse_phrase_content(&content);
            (items, comments, actual_name)
        }
    } else {
        (Vec::new(), Vec::new(), actual_name)
    }
}

/// 保存自定义短语到指定文件（若不存在则自动创建，并写入标准头部说明）
pub fn save_custom_phrases(
    user_dir: &str,
    items: Vec<CustomPhraseItem>,
    target_file: Option<&str>,
    active_schema_id: Option<&str>,
) -> Result<String, String> {
    let file_name = if let Some(f) = target_file {
        if !f.trim().is_empty() {
            f.trim().to_string()
        } else {
            get_recommended_phrase_file(user_dir, active_schema_id.unwrap_or(""))
        }
    } else {
        get_recommended_phrase_file(user_dir, active_schema_id.unwrap_or(""))
    };

    let p = Path::new(user_dir).join(&file_name);

    let mut out = String::new();
    if file_name.ends_with(".dict.yaml") {
        let dict_name = file_name.trim_end_matches(".dict.yaml");
        out.push_str("# Rime dictionary\n");
        out.push_str("# encoding: utf-8\n");
        out.push_str("# 本文件由 WeaselTune 自动生成并安全维护\n");
        out.push_str("---\n");
        out.push_str(&format!("name: {}\n", dict_name));
        out.push_str("version: \"LTS\"\n");
        out.push_str("sort: by_weight\n");
        out.push_str("use_preset_vocabulary: false\n");
        out.push_str("...\n");
    } else {
        out.push_str(&format!("# Rime table: {}\n", file_name));
        out.push_str("# 编码规范: 词条<Tab>编码<Tab>权重\n");
        if file_name.contains("double") {
            out.push_str("# 适用范围: 双拼方案专用（小鹤双拼、自然码、微软双拼等两键编码方案）\n");
        } else {
            out.push_str("# 适用范围: 全拼方案专用（标准汉语全拼）\n");
        }
        out.push_str("# 本文件由 WeaselTune 自动生成并安全维护\n\n");
    }

    for item in items {
        if item.text.trim().is_empty() || item.code.trim().is_empty() {
            continue;
        }
        if let Some(w) = item.weight {
            out.push_str(&format!("{}\t{}\t{}\n", item.text.trim(), item.code.trim(), w));
        } else {
            out.push_str(&format!("{}\t{}\n", item.text.trim(), item.code.trim()));
        }
    }

    fs::write(&p, out).map_err(|e| format!("保存 {} 失败: {}", file_name, e))?;

    // 若本地存在万象拼音方案且保存的是全拼 custom_phrase.txt，同步生成万象所需的 custom_phrase.dict.yaml
    if file_name == "custom_phrase.txt" {
        let _ = sync_custom_phrase_dict_for_wanxiang(user_dir);
    }

    Ok(file_name)
}

/// 检查用户目录下是否存在万象拼音系列方案
pub fn has_wanxiang_schema(user_dir: &str) -> bool {
    let u_path = Path::new(user_dir);
    [
        "wanxiang",
        "wanxiang_pinyin",
        "wanxiang_t9",
        "wanxiang_t9i",
        "wanxiang_lite",
        "wanxiang_pro",
        "wanxiang_pure",
    ]
    .iter()
    .any(|id| u_path.join(format!("{}.schema.yaml", id)).exists())
}

/// 将 custom_phrase.txt 同步生成为万象拼音所需的 custom_phrase.dict.yaml
/// 万象通过 lua_filter@*wanxiang.custom_phrase 读取编译后的 custom_phrase 词典，不直接读 custom_phrase.txt
pub fn sync_custom_phrase_dict_for_wanxiang(user_dir: &str) -> Result<bool, String> {
    if !has_wanxiang_schema(user_dir) {
        return Ok(false);
    }
    let u_path = Path::new(user_dir);
    let txt_path = u_path.join("custom_phrase.txt");
    if !txt_path.exists() {
        return Ok(false);
    }

    let raw = fs::read_to_string(&txt_path)
        .map_err(|e| format!("读取 custom_phrase.txt 失败: {}", e))?;
    let (items, _) = parse_phrase_content(&raw);
    if items.is_empty() {
        return Ok(false);
    }

    let mut out = String::new();
    out.push_str("# Rime dictionary\n");
    out.push_str("# encoding: utf-8\n");
    out.push_str("# 由 WeaselTune 自动从 custom_phrase.txt 同步生成（供万象拼音 custom_phrase 词典使用）\n");
    out.push_str("---\n");
    out.push_str("name: custom_phrase\n");
    out.push_str("version: \"LTS\"\n");
    out.push_str("sort: by_weight\n");
    out.push_str("use_preset_vocabulary: false\n");
    out.push_str("...\n");

    for item in items {
        let text = item.text.trim();
        let code = item.code.trim();
        if text.is_empty() || code.is_empty() {
            continue;
        }
        if let Some(w) = item.weight {
            out.push_str(&format!("{}\t{}\t{}\n", text, code, w));
        } else {
            out.push_str(&format!("{}\t{}\n", text, code));
        }
    }

    let dict_path = u_path.join("custom_phrase.dict.yaml");
    fs::write(&dict_path, out)
        .map_err(|e| format!("同步写入 custom_phrase.dict.yaml 失败: {}", e))?;
    Ok(true)
}
