// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.5 模型响应录制与回放：hard key 7 项 / soft key 6 项分层匹配、脱敏与权限标注。
//! hard 未命中或重复命中一律 FixtureMiss，绝不回退 live API。

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use maingodspace_core::model::FixtureKeys;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::prompt::CallType;

pub const EXPECTED_HARD_KEY: [&str; 7] = [
    "role_id", "world_id", "round", "call_type",
    "call_seq", "fixture_epoch", "character_card_version",
];
pub const EXPECTED_SOFT_KEY: [&str; 6] = [
    "prompt_hash", "world_data_version", "rules_version",
    "system_prompt_version", "model_name", "model_parameters",
];

/// 规范化 JSON：递归按键排序，保证 model_parameters 等对象比较确定。
pub fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let items: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", serde_json::to_string(k).unwrap_or_default(), canonical_json(&map[k])))
                .collect();
            format!("{{{}}}", items.join(","))
        }
        Value::Array(arr) => format!("[{}]", arr.iter().map(canonical_json).collect::<Vec<_>>().join(",")),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureIdentity {
    // hard key（7 项）
    pub role_id: String,
    pub world_id: String,
    pub round: u32,
    pub call_type: CallType,
    pub call_seq: u32,
    pub fixture_epoch: u32,
    pub character_card_version: String,
    // soft key（6 项）
    pub prompt_hash: String,
    pub world_data_version: String,
    pub rules_version: String,
    pub system_prompt_version: String,
    pub model_name: String,
    pub model_parameters: String,
}

impl FixtureIdentity {
    pub fn value_for(&self, key: &str) -> Option<String> {
        Some(match key {
            "role_id" => self.role_id.clone(),
            "world_id" => self.world_id.clone(),
            "round" => self.round.to_string(),
            "call_type" => self.call_type.as_str().to_string(),
            "call_seq" => self.call_seq.to_string(),
            "fixture_epoch" => self.fixture_epoch.to_string(),
            "character_card_version" => self.character_card_version.clone(),
            "prompt_hash" => self.prompt_hash.clone(),
            "world_data_version" => self.world_data_version.clone(),
            "rules_version" => self.rules_version.clone(),
            "system_prompt_version" => self.system_prompt_version.clone(),
            "model_name" => self.model_name.clone(),
            "model_parameters" => self.model_parameters.clone(),
            _ => return None,
        })
    }

    pub fn hard_tuple(&self) -> (String, String, u32, CallType, u32, u32, String) {
        (
            self.role_id.clone(),
            self.world_id.clone(),
            self.round,
            self.call_type,
            self.call_seq,
            self.fixture_epoch,
            self.character_card_version.clone(),
        )
    }
}

/// 校验 constants.json 的 fixture 键定义与规格一致。
pub fn validate_fixture_keys(keys: &FixtureKeys) -> Vec<String> {
    let mut errs = Vec::new();
    if keys.hard_key.len() != EXPECTED_HARD_KEY.len()
        || !EXPECTED_HARD_KEY.iter().all(|k| keys.hard_key.iter().any(|x| x == k))
    {
        errs.push("fixture.hard_key 必须为规格 6.5 的 7 个字段".into());
    }
    if keys.soft_key.len() != EXPECTED_SOFT_KEY.len()
        || !EXPECTED_SOFT_KEY.iter().all(|k| keys.soft_key.iter().any(|x| x == k))
    {
        errs.push("fixture.soft_key 必须为规格 6.5 的 6 个字段".into());
    }
    errs
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixtureRecord {
    pub id: String,
    pub identity: FixtureIdentity,
    /// 文件级权限标注："public" 或 "private"；私聊正文不得写入普通公开日志。
    pub visibility: String,
    /// 请求摘要不含 API 密钥、Authorization 头与本地绝对路径。
    pub request_summary: Value,
    pub response_text: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FixtureMatch {
    Hit(FixtureRecord),
    Stale { record: FixtureRecord, stale_fields: Vec<String> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum FixtureLookupError {
    Miss { detail: String },
    Duplicate { ids: Vec<String> },
}

#[derive(Debug, Clone, Default)]
pub struct FixtureStore {
    pub records: Vec<FixtureRecord>,
    pub dir: PathBuf,
}

impl FixtureStore {
    /// 读取 recordings/ 下所有 .jsonl 文件；文件级 visibility 随记录保存。
    pub fn load(dir: &Path) -> Result<Self, String> {
        let mut records = Vec::new();
        if !dir.exists() {
            return Ok(Self { records, dir: dir.to_path_buf() });
        }
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .map_err(|e| format!("读取 recordings 目录失败：{}", e))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
            .collect();
        files.sort();
        for path in files {
            let content = fs::read_to_string(&path)
                .map_err(|e| format!("读取 fixture 文件 {} 失败：{}", path.display(), e))?;
            for (idx, line) in content.lines().enumerate() {
                let line = line.trim();
                if line.is_empty() { continue; }
                let mut rec: FixtureRecord = serde_json::from_str(line)
                    .map_err(|e| format!("fixture 解析失败 {}:{}：{}", path.display(), idx + 1, e))?;
                if rec.visibility.is_empty() {
                    rec.visibility = "private".into();
                }
                records.push(rec);
            }
        }
        Ok(Self { records, dir: dir.to_path_buf() })
    }

    /// hard key 全对才算命中；未命中或重复命中立即报错，绝不回退 live。
    /// hard 命中但 soft 不一致返回 Stale，附过期字段清单。
    pub fn lookup(
        &self,
        identity: &FixtureIdentity,
        keys: &FixtureKeys,
    ) -> Result<FixtureMatch, FixtureLookupError> {
        let mut candidates: Vec<&FixtureRecord> = self.records.iter()
            .filter(|r| keys.hard_key.iter().all(|k| r.identity.value_for(k) == identity.value_for(k)))
            .collect();
        if candidates.is_empty() {
            let hard_desc = keys.hard_key.iter()
                .map(|k| format!("{}={}", k, identity.value_for(k).unwrap_or_default()))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(FixtureLookupError::Miss { detail: hard_desc });
        }
        if candidates.len() > 1 {
            let mut ids: Vec<String> = candidates.iter().map(|r| r.id.clone()).collect();
            ids.sort();
            return Err(FixtureLookupError::Duplicate { ids });
        }
        let record = candidates.remove(0).clone();
        let stale_fields: Vec<String> = keys.soft_key.iter()
            .filter(|k| record.identity.value_for(k) != identity.value_for(k))
            .map(|s| (*s).to_string())
            .collect();
        if stale_fields.is_empty() {
            Ok(FixtureMatch::Hit(record))
        } else {
            Ok(FixtureMatch::Stale { record, stale_fields })
        }
    }

    /// 过期清单：列出软键变了的字段和对应 fixture id（供 --strict 与 refixture 使用）。
    pub fn stale_report(
        &self,
        identity: &FixtureIdentity,
        keys: &FixtureKeys,
    ) -> Option<(Vec<String>, Vec<String>)> {
        match self.lookup(identity, keys) {
            Ok(FixtureMatch::Stale { record, stale_fields }) => {
                Some((stale_fields, vec![record.id]))
            }
            _ => None,
        }
    }

    /// 权限过滤：第三方角色读取 fixture 列表时不得看到原始请求内容或私聊正文。
    pub fn entries_for_role(&self, role_id: &str) -> Vec<FixtureRecord> {
        self.records.iter()
            .filter(|r| r.identity.role_id == role_id || (r.visibility == "public"
                && response_is_public(r.identity.call_type, &r.response_text)))
            .cloned()
            .collect()
    }
}

/// 旧录制可能把发起私聊的输出错误标为公开。无法判断通道时仅允许本人回放。
pub(crate) fn response_is_public(stage: CallType, raw: &str) -> bool {
    let Ok(response) = serde_json::from_str::<Value>(raw) else { return false };
    match stage {
        CallType::Communication => response["communication"]["channel"] == "public"
            && response["communication"]["target_id"].is_null(),
        CallType::PrivateReply => false,
        CallType::Action => response.is_object() && response["communication"].is_null(),
    }
}

/// 对写入 recordings 的文本做脱敏：移除 API 密钥、Authorization 头与本地绝对路径。
pub fn redact_text(text: &str) -> String {
    let mut out = text.to_string();
    for marker in ["sk-", "Bearer ", "api_key=", "apiKey="] {
        if let Some(pos) = out.find(marker) {
            let tail = &out[pos + marker.len()..];
            let end = tail.find(|c: char| c.is_whitespace() || c == '"' || c == ',' || c == '}')
                .unwrap_or(tail.len());
            let secret = &tail[..end];
            if !secret.is_empty() {
                out = out.replace(&format!("{}{}", marker, secret), &format!("{}[REDACTED]", marker));
            }
        }
    }
    out = out.replace("/root/", "[REDACTED_PATH]/")
        .replace("/workspace/", "[REDACTED_PATH]/")
        .replace("/home/", "[REDACTED_PATH]/")
        .replace("%APPDATA%", "[REDACTED_PATH]")
        .replace("C:\\Users\\", "C:\\[REDACTED_PATH]\\");
    out
}

pub fn sanitize_value(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::String(redact_text(s)),
        Value::Array(arr) => Value::Array(arr.iter().map(sanitize_value).collect()),
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                let key_lower = k.to_lowercase();
                if key_lower.contains("api_key") || key_lower.contains("authorization") || key_lower == "token" {
                    out.insert(k.clone(), Value::String("[REDACTED]".into()));
                } else {
                    out.insert(k.clone(), sanitize_value(v));
                }
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

/// live 模式追加写入一条录制；私聊必须标记 visibility="private" 且不得写正文入公开日志。
pub fn append_recording(dir: &Path, record: &FixtureRecord) -> Result<PathBuf, String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("创建 recordings 目录失败：{}", e))?;
    let safe = FixtureRecord {
        id: record.id.clone(),
        identity: record.identity.clone(),
        visibility: record.visibility.clone(),
        request_summary: sanitize_value(&record.request_summary),
        response_text: redact_text(&record.response_text),
        created_at: record.created_at.clone(),
    };
    let line = serde_json::to_string(&safe)
        .map_err(|e| format!("fixture 序列化失败：{}", e))?;
    let filename = format!("{}-{}.jsonl", safe.identity.role_id, safe.identity.world_id);
    let path = dir.join(filename);
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("打开录制文件 {} 失败：{}", path.display(), e))?;
    writeln!(file, "{}", line)
        .map_err(|e| format!("写入录制文件失败：{}", e))?;
    Ok(path)
}

/// 构造录制请求摘要：只含调用身份与 prompt_hash，不含 prompt 全文、密钥与本地路径。
pub fn request_summary(identity: &FixtureIdentity, max_tokens: u32) -> Value {
    sanitize_value(&serde_json::json!({
        "role_id": identity.role_id,
        "world_id": identity.world_id,
        "round": identity.round,
        "call_type": identity.call_type.as_str(),
        "call_seq": identity.call_seq,
        "fixture_epoch": identity.fixture_epoch,
        "character_card_version": identity.character_card_version,
        "prompt_hash": identity.prompt_hash,
        "world_data_version": identity.world_data_version,
        "rules_version": identity.rules_version,
        "system_prompt_version": identity.system_prompt_version,
        "model_name": identity.model_name,
        "model_parameters": identity.model_parameters,
        "max_tokens": max_tokens,
    }))
}
