// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 5.4 伤害与死亡（纯函数，Engine 调用；AI 不得宣布伤害数值或死亡状态）。

/// 伤害结算：HP 不低于 0；归零即死亡，且普通治疗不得复活。
pub fn apply_damage(hp: i32, amount: i32) -> (i32, bool) {
    let damage = amount.max(0);
    let new_hp = (hp - damage).max(0);
    (new_hp, new_hp == 0)
}

/// 普通治疗只对存活角色生效，不得超过 max_hp，且不能逆转死亡。
pub fn apply_heal(hp: i32, max_hp: i32, amount: i32) -> i32 {
    if hp <= 0 {
        return 0;
    }
    (hp + amount.max(0)).min(max_hp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_and_death_are_program_determined() {
        assert_eq!(apply_damage(5, 2), (3, false));
        assert_eq!(apply_damage(3, 3), (0, true));
        assert_eq!(apply_damage(3, 99), (0, true));
        assert_eq!(apply_heal(0, 10, 5), 0); // 死亡不可被普通治疗逆转
        assert_eq!(apply_heal(6, 10, 8), 10);
    }
}
