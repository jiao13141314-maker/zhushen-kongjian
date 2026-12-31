// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 价格与神力额度计算：所有数值来自外置 constants.json（10.4 / 验收 18）。

use crate::model::{Constants, InterventionPrices, TreasuryRules};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterventionKind {
    AirDrop,
    RewriteFact,
    Reroll,
    DeathOverride,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewardKind {
    AttributePlus1,
    SkillPlus1,
    Bloodline,
}

pub fn intervention_price(prices: &InterventionPrices, kind: InterventionKind) -> i32 {
    match kind {
        InterventionKind::AirDrop => prices.air_drop,
        InterventionKind::RewriteFact => prices.rewrite_fact,
        InterventionKind::Reroll => prices.reroll,
        InterventionKind::DeathOverride => prices.death_override,
    }
}

pub fn reward_price(prices: &InterventionPrices, kind: RewardKind) -> i32 {
    match kind {
        RewardKind::AttributePlus1 => prices.reward_attribute_plus1,
        RewardKind::SkillPlus1 => prices.reward_skill_plus1,
        RewardKind::Bloodline => prices.reward_bloodline,
    }
}

/// 开局本局额度 = floor(金库 × ratio)；划定时不从金库再次扣除。
pub fn run_budget(vault_balance: i32, treasury: &TreasuryRules) -> i32 {
    (f64::from(vault_balance) * treasury.run_budget_ratio).floor() as i32
}

/// 账本示例（10.1）：1000 → 奖励 200 → 消费 100 ⇒ 金库 1100 / 本局可用 800 / 本局已花 100。
pub fn apply_ledger_event(
    current: (i32, i32, i32),
    delta: i32,
    treasury: &TreasuryRules,
) -> (i32, i32, i32) {
    let (vault, available, spent) = current;
    let new_vault = vault + delta;
    let new_available = available + delta;
    let new_spent = if delta < 0 { spent - delta } else { spent };
    let _ = treasury; // 比例只在开局划定额度时使用，消费/奖励同时增减金库与本局可用。
    (new_vault, new_available, new_spent)
}

pub fn default_price_table(constants: &Constants) -> i32 {
    intervention_price(&constants.interventions, InterventionKind::DeathOverride)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_come_from_constants() {
        let mut c = serde_json::from_str::<Constants>(include_str!("../../../data/constants.json")).unwrap();
        assert_eq!(default_price_table(&c), 100);
        c.interventions.death_override = 77;
        assert_eq!(default_price_table(&c), 77);
        assert_eq!(intervention_price(&c.interventions, InterventionKind::AirDrop), 30);
        assert_eq!(intervention_price(&c.interventions, InterventionKind::RewriteFact), 50);
        assert_eq!(intervention_price(&c.interventions, InterventionKind::Reroll), 40);
        assert_eq!(reward_price(&c.interventions, RewardKind::AttributePlus1), 120);
        assert_eq!(reward_price(&c.interventions, RewardKind::SkillPlus1), 80);
        assert_eq!(reward_price(&c.interventions, RewardKind::Bloodline), 300);
    }

    #[test]
    fn treasury_math_matches_spec_10_1() {
        let c: Constants = serde_json::from_str(include_str!("../../../data/constants.json")).unwrap();
        let mut state = (c.treasury.initial_balance, run_budget(c.treasury.initial_balance, &c.treasury), 0);
        assert_eq!(state, (1000, 700, 0));
        state = apply_ledger_event(state, 200, &c.treasury);
        assert_eq!(state, (1200, 900, 0));
        state = apply_ledger_event(state, -100, &c.treasury);
        assert_eq!(state, (1100, 800, 100));
        // 下一局按当前金库重新划定 70%
        assert_eq!(run_budget(state.0, &c.treasury), 770);
    }
}
