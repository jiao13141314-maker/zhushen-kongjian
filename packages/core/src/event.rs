// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 12.2 事件链完整性审计（验收 20：日志能还原意图、校验、骰点、结果与状态变化）。
//! 纯函数：只检查同一 correlation_id 的事件序列，不做 IO。

use crate::model::EventEntry;

/// 状态变化类事件：足以证明客观状态被程序真实改写。
const STATE_CHANGE_EVENTS: [&str; 6] = [
    "DamageApplied",
    "ItemGranted",
    "WorldFactChanged",
    "WorldAdvanced",
    "EnemyDamaged",
    "EnemyDefeated",
];

/// 审计一次行动的完整事件链；返回人话错误清单，空列表表示可完整还原。
pub fn audit_action_chain(events: &[&EventEntry], correlation_id: &str) -> Vec<String> {
    let mut chain: Vec<&EventEntry> = events
        .iter()
        .copied()
        .filter(|e| e.correlation_id == correlation_id)
        .collect();
    chain.sort_by_key(|e| (e.save_seq, e.event_id.as_str()));
    let mut errs = Vec::new();

    let intent = chain.iter().find(|e| e.event_type == "ActionSubmitted");
    match intent {
        Some(e) if !e.payload.get("action_id").is_some() || !e.payload.get("intent").is_some() => {
            errs.push("ActionSubmitted 缺少 action_id 或 intent（意图不可还原）".into());
        }
        None => errs.push("缺少 ActionSubmitted（意图不可还原）".into()),
        _ => {}
    }

    let ordered = chain.iter().find(|e| e.event_type == "ActionOrdered");
    match ordered {
        Some(e) if !e.payload.get("action_order").is_some() || !e.payload.get("basis").is_some() => {
            errs.push("ActionOrdered 缺少 action_order 或 basis（排序校验不可还原）".into());
        }
        None => errs.push("缺少 ActionOrdered（排序校验不可还原）".into()),
        _ => {}
    }

    let check = chain.iter().find(|e| e.event_type == "CheckResolved");
    match check {
        Some(e) => {
            let rolls = e.payload.get("rolls").and_then(|v| v.as_array());
            let valid_rolls = rolls.is_some_and(|r| {
                r.len() == 3 && r.iter().all(|d| d.as_u64().is_some_and(|v| (1..=6).contains(&v)))
            });
            if !valid_rolls {
                errs.push("CheckResolved 缺少合法的 3 个 d6 rolls（骰点不可还原）".into());
            }
            for field in ["modifier", "total", "target", "success"] {
                if !e.payload.get(field).is_some() {
                    errs.push(format!("CheckResolved 缺少 {}（裁定结果不可还原）", field));
                }
            }
        }
        None => errs.push("缺少 CheckResolved（骰点与裁定结果不可还原）".into()),
    }

    if !chain.iter().any(|e| STATE_CHANGE_EVENTS.contains(&e.event_type.as_str())) {
        errs.push("缺少状态变化事件（DamageApplied / ItemGranted / WorldFactChanged / WorldAdvanced）".into());
    }

    for pair in chain.windows(2) {
        if pair[0].save_seq > pair[1].save_seq {
            errs.push(format!(
                "save_seq 非单调：{} ({}) > {} ({})",
                pair[0].event_id, pair[0].save_seq, pair[1].event_id, pair[1].save_seq
            ));
        }
    }
    errs
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(event_type: &str, save_seq: u64, payload: serde_json::Value) -> EventEntry {
        EventEntry {
            event_id: format!("evt-{}", event_type),
            timestamp: "2026-12-26T00:00:00Z".into(),
            event_type: event_type.into(),
            actor_id: Some("R01".into()),
            target_id: None,
            payload,
            visibility: "public".into(),
            source: "program".into(),
            round_id: 1,
            correlation_id: "corr-1".into(),
            parent_event_id: None,
            save_seq,
        }
    }

    fn full_chain() -> Vec<EventEntry> {
        vec![
            entry("ActionSubmitted", 1, json!({"action_id": "force_door", "intent": "推门"})),
            entry("ActionOrdered", 2, json!({"action_order": 0, "basis": "priority"})),
            entry("CheckResolved", 3, json!({"rolls": [3, 4, 5], "modifier": 2, "total": 14, "target": 14, "success": true})),
            entry("WorldFactChanged", 4, json!({"fact_id": "door_locked", "old": true, "new": false})),
        ]
    }

    #[test]
    fn complete_chain_audits_clean() {
        let chain = full_chain();
        let refs: Vec<&EventEntry> = chain.iter().collect();
        assert!(audit_action_chain(&refs, "corr-1").is_empty());
    }

    #[test]
    fn missing_any_link_is_reported() {
        let chain = full_chain();
        for skip in 0..4 {
            let partial: Vec<&EventEntry> = chain.iter().enumerate()
                .filter(|(i, _)| *i != skip)
                .map(|(_, e)| e)
                .collect();
            let errs = audit_action_chain(&partial, "corr-1");
            assert!(!errs.is_empty(), "缺少第 {} 环应报错", skip);
        }
    }
}
