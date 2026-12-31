// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.1 上下文裁剪与输入预算（纯函数，无 IO、无系统随机源）。
//! 永不裁：角色卡、当前动作集、本回合可见信息、本回合私聊原文。
//! 可裁顺序：更早的公开对话 → 更早的记忆 → 更早的事件。

use maingodspace_core::model::ContextBudget;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicMessage {
    pub round: u32,
    pub speaker: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateMessage {
    pub round: u32,
    pub from: String,
    pub to: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryItem {
    pub round: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextEvent {
    pub round: u32,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct ContextInput {
    pub current_round: u32,
    pub public_messages: Vec<PublicMessage>,
    /// 只允许传入本回合内该角色参与的一问一答原文；跨回合由调用方过滤。
    pub private_messages: Vec<PrivateMessage>,
    pub memories: Vec<MemoryItem>,
    pub events: Vec<ContextEvent>,
    /// 由程序生成的「XX 与 YY 私聊（内容不可见）」，不得由 AI 自行生成。
    pub public_notices: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TrimmedContext {
    pub public_lines: Vec<String>,
    pub private_lines: Vec<String>,
    pub memory_lines: Vec<String>,
    pub event_lines: Vec<String>,
    pub notice_lines: Vec<String>,
    pub omitted_public: usize,
    pub omitted_memories: usize,
    pub omitted_events: usize,
    pub trim_count: usize,
    pub estimated_tokens: u32,
}

/// 保守 token 估算：中文/全角按 1 字 1 token，ASCII 按 4 字符 1 token。
/// 纯函数、确定性，不依赖任何外部分词器。
pub fn estimate_tokens(text: &str) -> u32 {
    let mut units = 0u32;
    let mut ascii_run = 0u32;
    for ch in text.chars() {
        if ch.is_ascii() {
            ascii_run += 1;
        } else {
            units += 1;
            if ascii_run > 0 {
                units += ascii_run.div_ceil(4);
                ascii_run = 0;
            }
        }
    }
    units + ascii_run.div_ceil(4)
}

fn truncate_chars(s: &str, max_chars: u32) -> (String, bool) {
    let max = max_chars as usize;
    if s.chars().count() <= max {
        return (s.to_string(), false);
    }
    let prefix: String = s.chars().take(max).collect();
    (prefix, true)
}

/// 省略处写「…（省略 N 条）」。
pub fn omission_line(count: usize) -> String {
    format!("…（省略 {} 条）", count)
}

impl TrimmedContext {
    pub fn within_limit(&self, budget: &ContextBudget) -> bool {
        self.estimated_tokens <= budget.input_token_limit
    }
}

fn sum_tokens(rows: &[(u32, String)]) -> u32 {
    rows.iter().map(|(_, s)| estimate_tokens(s) + 1).sum() // 含行分隔符
}

/// 从最旧开始淘汰 `rows`，直到 total <= limit；返回本层淘汰条数。
fn trim_oldest(
    rows: &mut Vec<(u32, String)>,
    other_a: &[(u32, String)],
    other_b: &[(u32, String)],
    protected_tokens: u32,
    limit: u32,
    trim_count: &mut usize,
) -> usize {
    rows.sort_by_key(|(r, _)| *r);
    let mut total = protected_tokens + sum_tokens(rows) + sum_tokens(other_a) + sum_tokens(other_b);
    let mut dropped = 0;
    for (_, row) in rows.iter() {
        if total <= limit { break }
        total -= estimate_tokens(row) + 1;
        dropped += 1;
    }
    rows.drain(..dropped);
    *trim_count += dropped;
    dropped
}

/// 按 6.1 裁剪上下文。
/// `fixed_tokens` 为永不裁部分（角色卡 + 当前动作集 + 本回合可见信息）的 token 估算，
/// 本回合私聊原文与程序生成的私聊权限提示同样永不裁。
pub fn trim_context(
    input: &ContextInput,
    budget: &ContextBudget,
    fixed_tokens: u32,
) -> TrimmedContext {
    let mut out = TrimmedContext::default();
    let mut truncated_chars = 0usize;

    // 1) 公开对话只带最近 recent_public_rounds 回合，每条截断 public_message_max_chars 字符。
    let mut removable_public: Vec<(u32, String)> = Vec::new();
    for msg in &input.public_messages {
        if msg.round > input.current_round || input.current_round - msg.round >= budget.recent_public_rounds {
            out.omitted_public += 1;
            continue;
        }
        let (text, truncated) = truncate_chars(&msg.body, budget.public_message_max_chars);
        if truncated {
            truncated_chars += 1;
        }
        removable_public.push((msg.round, format!("[r{}] {}：{}", msg.round, msg.speaker, text)));
    }
    out.trim_count += out.omitted_public + truncated_chars;

    // 2) 私聊只带本回合内该角色参与的一问一答原文；跨回合不重复带，原文不裁。
    for msg in &input.private_messages {
        if msg.round == input.current_round {
            out.private_lines
                .push(format!("[r{}] {} → {}（私聊原文）：{}", msg.round, msg.from, msg.to, msg.body));
        }
    }
    out.notice_lines = input.public_notices.clone();

    // 3) 记忆摘要每条 ≤ memory_max_chars 字、总数 ≤ memory_max_items 条，按时间淘汰最旧。
    let mut removable_memory: Vec<(u32, String)> = input
        .memories
        .iter()
        .map(|item| {
            let (text, _) = truncate_chars(&item.text, budget.memory_max_chars);
            (item.round, format!("[r{}] {}", item.round, text))
        })
        .collect();
    removable_memory.sort_by_key(|(r, _)| *r);
    if removable_memory.len() > budget.memory_max_items as usize {
        let drop = removable_memory.len() - budget.memory_max_items as usize;
        out.omitted_memories = drop;
        out.trim_count += drop;
        removable_memory = removable_memory.split_off(drop);
    }

    // 4) 更早的事件按时间从旧到新可裁。
    let mut removable_event: Vec<(u32, String)> = input
        .events
        .iter()
        .map(|e| (e.round, format!("[r{}] {}", e.round, e.text)))
        .collect();
    removable_event.sort_by_key(|(r, _)| *r);

    let protected_tokens = fixed_tokens
        + out.private_lines.iter().map(|s| estimate_tokens(s) + 1).sum::<u32>()
        + out.notice_lines.iter().map(|s| estimate_tokens(s) + 1).sum::<u32>();
    // 为最多三条「…（省略 N 条）」提示预留 token，保证输出提示后仍不超限。
    let note_reserve = estimate_tokens(&omission_line(999_999)) * 3;
    let limit = budget.input_token_limit.saturating_sub(note_reserve);

    // 5) 超限时按「更早的公开对话 → 更早的记忆 → 更早的事件」依次裁。
    out.omitted_public += trim_oldest(
        &mut removable_public,
        &removable_memory,
        &removable_event,
        protected_tokens,
        limit,
        &mut out.trim_count,
    );
    out.omitted_memories += trim_oldest(
        &mut removable_memory,
        &removable_public,
        &removable_event,
        protected_tokens,
        limit,
        &mut out.trim_count,
    );
    out.omitted_events += trim_oldest(
        &mut removable_event,
        &removable_public,
        &removable_memory,
        protected_tokens,
        limit,
        &mut out.trim_count,
    );

    out.public_lines = removable_public.into_iter().map(|(_, s)| s).collect();
    out.memory_lines = removable_memory.into_iter().map(|(_, s)| s).collect();
    out.event_lines = removable_event.into_iter().map(|(_, s)| s).collect();

    let public_omitted = out.omitted_public + truncated_chars;
    if public_omitted > 0 {
        out.public_lines.push(omission_line(public_omitted));
    }
    if out.omitted_memories > 0 {
        out.memory_lines.push(omission_line(out.omitted_memories));
    }
    if out.omitted_events > 0 {
        out.event_lines.push(omission_line(out.omitted_events));
    }
    out.estimated_tokens = protected_tokens
        + out.public_lines.iter().map(|s| estimate_tokens(s)).sum::<u32>()
        + out.memory_lines.iter().map(|s| estimate_tokens(s)).sum::<u32>()
        + out.event_lines.iter().map(|s| estimate_tokens(s)).sum::<u32>();
    out
}
