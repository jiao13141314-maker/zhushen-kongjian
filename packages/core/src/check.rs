// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 5.2 检定修正映射与 3D6 检定（纯函数，参数全部来自 rules.json / constants.json）。

use crate::dice::derive_check_rolls;
use crate::model::{CheckRules, Difficulty, Equipment};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckOutcome {
    pub dice_total: i32,
    pub modifier: i32,
    pub total: i32,
    pub target: i32,
    pub success: bool,
    pub margin: i32,
}

/// 属性修正 = 属性值 - base（默认 base=2：1→-1、2→0、3→+1、4→+2、5→+3）。
pub fn attr_modifier(attr_value: i32, base: i32) -> i32 {
    attr_value - base
}

/// 技能等级修正 = 等级 × per_level（默认每级 +1）。
pub fn skill_modifier(level: i32, per_level: i32) -> i32 {
    level * per_level
}

/// 装备修正：只算该动作声明适用的装备，合计封顶 equipment_modifier_cap。
pub fn equipment_modifier(equipment: &[Equipment], action_id: &str, cap: i32) -> i32 {
    let sum: i32 = equipment
        .iter()
        .filter(|item| item.applicable_actions.iter().any(|a| a == action_id))
        .map(|item| item.modifier)
        .sum();
    sum.min(cap)
}

/// 一次检定的修正总计封顶 +6、下限 -3（边界来自 rules/constants）。
pub fn clamp_total_modifier(total: i32, rules: &CheckRules) -> i32 {
    total.clamp(rules.total_modifier_cap_minus, rules.total_modifier_cap_plus)
}

/// 汇总 5.2 的全部修正；other_modifiers 合计封顶 other_modifier_cap。
pub fn total_modifier(
    attr_value: i32,
    skill_level: i32,
    equipment: &[Equipment],
    action_id: &str,
    other_modifiers: &[i32],
    rules: &CheckRules,
) -> i32 {
    let attr = attr_modifier(attr_value, rules.attr_modifier_base);
    let skill = skill_modifier(skill_level, rules.skill_modifier_per_level);
    let equip = equipment_modifier(equipment, action_id, rules.equipment_modifier_cap);
    let other = other_modifiers
        .iter()
        .sum::<i32>()
        .clamp(0, rules.other_modifier_cap);
    clamp_total_modifier(attr + skill + equip + other, rules)
}

pub fn difficulty_target(difficulty: Difficulty, rules: &CheckRules) -> i32 {
    rules.difficulty.get(difficulty)
}

/// 3D6 + 修正 ≥ 难度即成功；结果完全由程序裁定。
pub fn check_3d6(rolls: &[u8], modifier: i32, target: i32) -> CheckOutcome {
    let dice_total: i32 = rolls.iter().map(|&d| i32::from(d)).sum();
    let total = dice_total + modifier;
    CheckOutcome {
        dice_total,
        modifier,
        total,
        target,
        success: total >= target,
        margin: total - target,
    }
}

/// 串联 5.6.1 骰子派生 → 5.2 修正映射 → 5.3 程序裁定，供 Engine 结算阶段调用。
/// AI 只能提供意图，不能传入骰值或裁定结果。
pub struct CheckContext<'a> {
    pub seed: u64,
    pub round: u32,
    pub action_order: u32,
    pub character_id: &'a str,
    pub check_id: &'a str,
    pub attr_value: i32,
    pub skill_level: i32,
    pub equipment: &'a [Equipment],
    pub action_id: &'a str,
    pub other_modifiers: &'a [i32],
    pub difficulty: Difficulty,
    pub re_roll_index: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCheck {
    pub rolls: Vec<u8>,
    pub modifier: i32,
    pub outcome: CheckOutcome,
}

pub fn resolve_check(ctx: &CheckContext<'_>, rules: &CheckRules) -> ResolvedCheck {
    let rolls = derive_check_rolls(
        ctx.seed,
        ctx.round,
        ctx.action_order,
        ctx.character_id,
        ctx.check_id,
        ctx.re_roll_index,
        rules,
    );
    let modifier = total_modifier(
        ctx.attr_value,
        ctx.skill_level,
        ctx.equipment,
        ctx.action_id,
        ctx.other_modifiers,
        rules,
    );
    let target = difficulty_target(ctx.difficulty, rules);
    let outcome = check_3d6(&rolls, modifier, target);
    ResolvedCheck { rolls, modifier, outcome }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DifficultyTable;

    fn rules() -> CheckRules {
        CheckRules {
            dice_count: 3,
            dice_sides: 6,
            difficulty: DifficultyTable { simple: 11, normal: 14, hard: 17 },
            attr_modifier_base: 2,
            attr_min: 1,
            attr_max: 5,
            skill_level_min: 0,
            skill_level_max: 3,
            skill_modifier_per_level: 1,
            equipment_modifier_cap: 2,
            other_modifier_cap: 2,
            total_modifier_cap_plus: 6,
            total_modifier_cap_minus: -3,
            check_attr_default: "观察".to_string(),
            attributes: vec!["体魄".into(), "观察".into(), "交际".into(), "意志".into()],
        }
    }

    #[test]
    fn attr_modifier_table_matches_spec_5_2() {
        let r = rules();
        let expected = [(1, -1), (2, 0), (3, 1), (4, 2), (5, 3)];
        for (attr, mod_) in expected {
            assert_eq!(attr_modifier(attr, r.attr_modifier_base), mod_);
        }
    }

    #[test]
    fn equipment_only_counts_applicable_and_caps_at_2() {
        let equip = vec![
            Equipment { id: "a".into(), name: "a".into(), modifier: 2, applicable_actions: vec!["strike".into()], damage_bonus: 0, armor_bonus: 0 },
            Equipment { id: "b".into(), name: "b".into(), modifier: 2, applicable_actions: vec!["strike".into()], damage_bonus: 0, armor_bonus: 0 },
            Equipment { id: "c".into(), name: "c".into(), modifier: 1, applicable_actions: vec!["other".into()], damage_bonus: 0, armor_bonus: 0 },
        ];
        assert_eq!(equipment_modifier(&equip, "strike", 2), 2);
        assert_eq!(equipment_modifier(&equip, "other", 2), 1);
        assert_eq!(equipment_modifier(&equip, "observe", 2), 0);
    }

    #[test]
    fn total_modifier_caps_at_plus6_and_minus3() {
        let r = rules();
        let equip = vec![Equipment {
            id: "e".into(), name: "e".into(), modifier: 2,
            applicable_actions: vec!["strike".into()],
            damage_bonus: 0, armor_bonus: 0,
        }];
        // 5(属性+3) + 3(技能+3) + 装备+2 + 其他+2 = +10 -> +6
        assert_eq!(total_modifier(5, 3, &equip, "strike", &[1, 1], &r), 6);
        // 1(属性-1) + 0 + 0 + 0 = -1
        assert_eq!(total_modifier(1, 0, &[], "observe", &[], &r), -1);
        assert_eq!(clamp_total_modifier(-10, &r), -3);
    }

    #[test]
    fn check_3d6_boundary_success() {
        let outcome = check_3d6(&[3, 3, 3], 2, 11);
        assert_eq!(outcome.dice_total, 9);
        assert_eq!(outcome.total, 11);
        assert!(outcome.success);
        assert_eq!(outcome.margin, 0);
        assert!(!check_3d6(&[3, 3, 3], 1, 11).success);
        assert_eq!(difficulty_target(Difficulty::Hard, &rules()), 17);
    }
}
