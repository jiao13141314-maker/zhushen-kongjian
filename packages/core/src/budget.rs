// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.6 调用预算、阶段时限与并发预占（纯函数；所有数值来自 constants.json）。
//! 逻辑提交次数 logical_calls 与实际发出的模型请求数 request_attempts 严格分离。

use crate::model::{AiBudget, ContextBudget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallStage {
    Communication,
    PrivateReply,
    Action,
}

/// 三阶段独立硬上限（communication / private_reply / action）。
pub fn stage_limit(stage: CallStage, budget: &AiBudget) -> u32 {
    match stage {
        CallStage::Communication => budget.stage_limits_seconds.communication,
        CallStage::PrivateReply => budget.stage_limits_seconds.private_reply,
        CallStage::Action => budget.stage_limits_seconds.action,
    }
}

/// 单次请求超时必须 ≤ 所在阶段剩余时间；不足时按剩余时间截断，不得跨阶段借时间。
pub fn effective_request_timeout(
    stage: CallStage,
    remaining_stage_seconds: u32,
    budget: &AiBudget,
) -> u32 {
    budget
        .request_timeout_seconds
        .min(remaining_stage_seconds)
        .min(stage_limit(stage, budget))
}

/// 单局模型请求硬上限 = 角色数 × 最大回合数 × calls_per_role_per_round（默认 5）。
pub fn run_request_attempt_limit(role_count: u32, max_rounds: u32, budget: &AiBudget) -> u32 {
    role_count.saturating_mul(max_rounds).saturating_mul(budget.calls_per_role_per_round)
}

/// 单局合法提交上限（仅统计通讯发起 / 私聊回应 / 行动，不随纠错增长）。
pub fn run_logical_call_limit(role_count: u32, max_rounds: u32, budget: &AiBudget) -> u32 {
    role_count
        .saturating_mul(max_rounds)
        .saturating_mul(budget.logical_calls_per_role_per_round)
}

/// 每角色每回合 3 次合法调用 + 2 次纠错余量（与网络重试共用）。
pub fn retry_allowance_per_role_per_round(budget: &AiBudget) -> u32 {
    budget
        .calls_per_role_per_round
        .saturating_sub(budget.logical_calls_per_role_per_round)
}

/// 请求发出前的原子预占位（纯函数形式）：占不到本阶段跳过该角色；已占的位在失败/超时/取消时不退回。
pub fn reserve_attempt(reserved: u32, limit: u32) -> Option<u32> {
    if reserved >= limit {
        None
    } else {
        Some(reserved + 1)
    }
}

/// 到达 80%（按 constants.json 配置）时提示；limit 为 0 时不触发。
pub fn warning_reached(reserved: u32, limit: u32, budget: &AiBudget) -> bool {
    if limit == 0 {
        return false;
    }
    f64::from(reserved) / f64::from(limit) >= budget.warning_threshold_ratio
}

/// 响应到达时是否超过阶段截止或整回合截止（v1.4：迟到响应一律丢弃并写 AIRequestLate）。
pub fn is_response_late(
    stage_elapsed: u32,
    stage: CallStage,
    round_elapsed: u32,
    budget: &AiBudget,
) -> bool {
    stage_elapsed > stage_limit(stage, budget) || round_elapsed > budget.round_deadline_seconds
}

/// 单局累计 token 是否触顶（默认 null 表示不限制）。
pub fn token_cap_reached(input_tokens: u64, output_tokens: u64, budget: &AiBudget) -> bool {
    budget
        .input_tokens_per_run
        .is_some_and(|cap| input_tokens >= cap)
        || budget
            .output_tokens_per_run
            .is_some_and(|cap| output_tokens >= cap)
}

/// 6.6 启动校验：三阶段之和 ≤ 整回合上限、单次超时 < 各阶段上限、
/// calls_per_role_per_round ≥ 5、单局 token 硬顶 ≥ 单次上限。
pub fn validate_budget(budget: &AiBudget, context: &ContextBudget) -> Vec<String> {
    let mut errs = Vec::new();
    let stages = stage_limit(CallStage::Communication, budget)
        + stage_limit(CallStage::PrivateReply, budget)
        + stage_limit(CallStage::Action, budget);
    if stages > budget.round_deadline_seconds {
        errs.push(format!(
            "ai_budget: 三阶段上限之和 {} > 整回合上限 {} 秒",
            stages, budget.round_deadline_seconds
        ));
    }
    for stage in [CallStage::Communication, CallStage::PrivateReply, CallStage::Action] {
        let limit = stage_limit(stage, budget);
        if budget.request_timeout_seconds >= limit {
            errs.push(format!("ai_budget: 单次超时必须 < 阶段 {:?} 上限 {} 秒", stage, limit));
        }
    }
    if budget.calls_per_role_per_round < 5 {
        errs.push("ai_budget: calls_per_role_per_round 必须 ≥ 5".into());
    }
    if budget.logical_calls_per_role_per_round > 3 {
        errs.push("ai_budget: logical_calls_per_role_per_round 不得超过 3".into());
    }
    if let Some(cap) = budget.input_tokens_per_run {
        if cap < u64::from(context.input_token_limit) {
            errs.push(format!("ai_budget: input_tokens_per_run 必须 ≥ {}", context.input_token_limit));
        }
    }
    if let Some(cap) = budget.output_tokens_per_run {
        if cap < u64::from(budget.max_tokens) {
            errs.push(format!("ai_budget: output_tokens_per_run 必须 ≥ {}", budget.max_tokens));
        }
    }
    errs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::StageLimits;

    fn budget() -> AiBudget {
        AiBudget {
            stage_limits_seconds: StageLimits { communication: 25, private_reply: 25, action: 35 },
            round_deadline_seconds: 90,
            request_timeout_seconds: 20,
            network_retries: 0,
            structure_retries_max: 2,
            max_tokens: 800,
            calls_per_role_per_round: 5,
            logical_calls_per_role_per_round: 3,
            input_tokens_per_run: None,
            output_tokens_per_run: None,
            warning_threshold_ratio: 0.80,
        }
    }

    fn context() -> ContextBudget {
        ContextBudget {
            recent_public_rounds: 2,
            public_message_max_chars: 200,
            memory_max_chars: 80,
            memory_max_items: 10,
            input_token_limit: 3000,
        }
    }

    #[test]
    fn stage_deadlines_and_timeout_truncation() {
        let b = budget();
        assert_eq!(stage_limit(CallStage::Communication, &b), 25);
        assert_eq!(stage_limit(CallStage::PrivateReply, &b), 25);
        assert_eq!(stage_limit(CallStage::Action, &b), 35);
        assert_eq!(effective_request_timeout(CallStage::Action, 20, &b), 20);
        assert_eq!(effective_request_timeout(CallStage::Action, 7, &b), 7);
        assert!(validate_budget(&b, &context()).is_empty());
    }

    #[test]
    fn logical_calls_and_request_attempts_are_separate() {
        let b = budget();
        assert_eq!(run_request_attempt_limit(3, 12, &b), 180);
        assert_eq!(run_logical_call_limit(3, 12, &b), 108);
        assert_eq!(retry_allowance_per_role_per_round(&b), 2);
        // 2 次纠错只增加 request_attempts，不增加 logical_calls。
        let mut reserved = 0;
        let mut logical = 0;
        for _ in 0..3 {
            reserved = reserve_attempt(reserved, run_request_attempt_limit(3, 12, &b)).unwrap();
            logical += 1;
        }
        for _ in 0..2 {
            reserved = reserve_attempt(reserved, run_request_attempt_limit(3, 12, &b)).unwrap();
        }
        assert_eq!((reserved, logical), (5, 3));
        assert!(warning_reached(reserved, 5, &b));
    }

    #[test]
    fn reservation_blocks_when_run_limit_reached_and_late_is_dropped() {
        let b = budget();
        let mut reserved = 0;
        let limit = run_request_attempt_limit(3, 12, &b);
        while let Some(next) = reserve_attempt(reserved, limit) {
            reserved = next;
        }
        assert_eq!(reserved, 180);
        assert_eq!(reserve_attempt(reserved, limit), None);
        assert!(!is_response_late(25, CallStage::Communication, 25, &b));
        assert!(is_response_late(26, CallStage::Communication, 26, &b));
        assert!(is_response_late(35, CallStage::Action, 91, &b));
        assert!(!token_cap_reached(1000, 100, &b));
    }
}
