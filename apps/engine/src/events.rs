// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 12.2 事件构造、可见性过滤与结构化日志（验收 20 / 40 / 50）。
//! 私聊正文只写入 private 事件，第三方上下文与公开日志不可见；主神复盘可读全文。

use maingodspace_core::model::EventEntry;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Default)]
pub struct EventBuilder {
    pub entries: Vec<EventEntry>,
    next_event_id: u64,
}

impl EventBuilder {
    // 事件字段与 data/schema/event.schema.json 一一对应，保持显式参数签名以方便审计调用点。
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        &mut self,
        event_type: &str,
        actor_id: Option<&str>,
        target_id: Option<&str>,
        payload: Value,
        visibility: &str,
        source: &str,
        round_id: u32,
        correlation_id: &str,
        save_seq: u64,
    ) -> EventEntry {
        self.next_event_id += 1;
        let entry = EventEntry {
            event_id: format!("evt-{:06}", self.next_event_id),
            timestamp: format!("round-{}", round_id),
            event_type: event_type.into(),
            actor_id: actor_id.map(str::to_string),
            target_id: target_id.map(str::to_string),
            payload,
            visibility: visibility.into(),
            source: source.into(),
            round_id,
            correlation_id: correlation_id.into(),
            parent_event_id: None,
            save_seq,
        };
        self.entries.push(entry.clone());
        entry
    }

    /// 公开日志 / 普通角色可见事件：剔除 private 与 main_god_only。
    pub fn public_entries(&self) -> Vec<&EventEntry> {
        self.entries.iter().filter(|e| e.visibility == "public").collect()
    }

    /// 复盘只读视图（主神权限）：可查看含私聊全文的全部事件，不改变任何状态。
    pub fn review_entries(&self) -> Vec<&EventEntry> {
        self.entries.iter().collect()
    }

    /// 角色可见事件（验收 7.3 / 50）：私聊正文仅双方可见，第三方只见公开「发生」事件。
    pub fn entries_for_role(&self, role_id: &str) -> Vec<&EventEntry> {
        self.entries
            .iter()
            .filter(|e| {
                e.visibility == "public"
                    || (e.visibility == "private"
                        && (e.actor_id.as_deref() == Some(role_id)
                            || e.target_id.as_deref() == Some(role_id)))
            })
            .collect()
    }

    /// 公开日志 JSONL：绝不包含私聊正文（规格 7.2 / 7.3）。
    pub fn to_jsonl(&self) -> String {
        Self::entries_to_jsonl(&self.public_entries())
    }

    /// 主神复盘只读 JSONL：包含 private 事件，仅限主神权限，不得写入普通公开日志。
    pub fn review_jsonl(&self) -> String {
        Self::entries_to_jsonl(&self.entries.iter().collect::<Vec<_>>())
    }

    fn entries_to_jsonl(entries: &[&EventEntry]) -> String {
        entries
            .iter()
            .map(|e| serde_json::to_string(e).expect("EventEntry 序列化 infallible"))
            .collect::<Vec<_>>()
            .join("\n")
            + if entries.is_empty() { "" } else { "\n" }
    }

    /// 确定性日志哈希（用于回放比对，不消费系统随机源）。
    pub fn hash(&self) -> String {
        let mut hasher = Sha256::new();
        for e in &self.entries {
            hasher.update(serde_json::to_string(e).expect("infallible").as_bytes());
            hasher.update(b"\n");
        }
        format!("{:x}", hasher.finalize())
    }

    /// 12.2 加载时截断日志尾部：丢弃 save_seq 大于存档 save_seq 的行并写 LogTailTruncated。
    pub fn truncate_after_save_seq(&mut self, snapshot_save_seq: u64) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| e.save_seq <= snapshot_save_seq);
        before - self.entries.len()
    }

    /// 从已落盘的日志行恢复事件构建器（仅用于审计/展示，不参与状态重建）。
    pub fn from_entries(entries: Vec<EventEntry>) -> Self {
        let next_event_id = entries.iter().filter_map(|e| {
            e.event_id.strip_prefix("evt-").and_then(|n| n.parse::<u64>().ok())
        }).max().unwrap_or(0);
        Self { entries, next_event_id }
    }

    /// 12.2 LogTailTruncated：记录被截断的存档之后日志行数与最大 save_seq。
    pub fn record_log_tail_truncated(
        &mut self,
        truncated_lines: usize,
        max_save_seq: u64,
        round_id: u32,
        correlation_id: &str,
        save_seq: u64,
    ) {
        self.push(
            "LogTailTruncated",
            Some("system"),
            None,
            serde_json::json!({"truncated_lines": truncated_lines, "max_save_seq": max_save_seq}),
            "public",
            "system",
            round_id,
            correlation_id,
            save_seq,
        );
    }
}
