// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 5.6.1 骰子与先攻的确定性派生（纯函数，不消费系统随机源）。

use sha2::{Digest, Sha256};

use crate::model::CheckRules;

/// 初掷 re_roll_index = 0；重掷 = 1（v1.4，同一检定最多重掷 1 次）。
pub const RE_ROLL_INITIAL: u8 = 0;
pub const RE_ROLL_LIMIT: u8 = 1;

/// 由属性直接派生先攻，不掷骰：initiative = 2 × 体魄 + 观察。
pub fn initiative(body: i32, observation: i32) -> i32 {
    2 * body + observation
}

/// 确定性派生 3 个 d6：H(seed, round, action_order, character_id, check_id, re_roll_index)。
/// 与并发请求返回顺序无关；排序完成拿到 action_order 之后才调用。
pub fn derive_check_rolls(
    seed: u64,
    round: u32,
    action_order: u32,
    character_id: &str,
    check_id: &str,
    re_roll_index: u8,
    rules: &CheckRules,
) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(format!(
        "{}|{}|{}|{}|{}|{}",
        seed, round, action_order, character_id, check_id, re_roll_index
    ));
    let digest = hasher.finalize();
    let sides = rules.dice_sides.max(1) as u16;
    (0..rules.dice_count as usize)
        .map(|i| (u16::from(digest[i % digest.len()]) % sides + 1) as u8)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> CheckRules {
        CheckRules {
            dice_count: 3,
            dice_sides: 6,
            difficulty: crate::model::DifficultyTable { simple: 11, normal: 14, hard: 17 },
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
    fn dice_derivation_is_deterministic_and_in_range() {
        let r = rules();
        let a = derive_check_rolls(42, 1, 0, "R01", "observe-1", 0, &r);
        let b = derive_check_rolls(42, 1, 0, "R01", "observe-1", 0, &r);
        assert_eq!(a, b);
        assert_eq!(a.len(), 3);
        assert!(a.iter().all(|&d| (1..=6).contains(&d)));
    }

    #[test]
    fn re_roll_index_changes_result() {
        let r = rules();
        let first = derive_check_rolls(42, 1, 0, "R01", "observe-1", RE_ROLL_INITIAL, &r);
        let second = derive_check_rolls(42, 1, 0, "R01", "observe-1", 1, &r);
        assert_ne!(first, second);
        assert_eq!(RE_ROLL_INITIAL, 0);
        assert_eq!(RE_ROLL_LIMIT, 1);
    }

    #[test]
    fn any_input_field_changes_digest() {
        let r = rules();
        let base = derive_check_rolls(42, 1, 0, "R01", "c1", 0, &r);
        assert_ne!(base, derive_check_rolls(43, 1, 0, "R01", "c1", 0, &r));
        assert_ne!(base, derive_check_rolls(42, 2, 0, "R01", "c1", 0, &r));
        assert_ne!(base, derive_check_rolls(42, 1, 1, "R01", "c1", 0, &r));
        assert_ne!(base, derive_check_rolls(42, 1, 0, "R02", "c1", 0, &r));
        assert_ne!(base, derive_check_rolls(42, 1, 0, "R01", "c2", 0, &r));
    }

    #[test]
    fn initiative_matches_formula() {
        assert_eq!(initiative(4, 2), 10); // R02 大孟
        assert_eq!(initiative(2, 4), 8);  // R01 沈九
        assert_eq!(initiative(3, 3), 9);  // R03 阿岚
    }
}
