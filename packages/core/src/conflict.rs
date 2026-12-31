// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 5.6 同回合冲突的确定性裁决顺序：priority → initiative → character_id（纯函数）。

use crate::model::Priority;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionOrderInput {
    pub action_id: String,
    pub character_id: String,
    pub priority: Priority,
    pub initiative: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderedAction {
    /// 排序后的序位（0-based），随后作为 5.6.1 骰子派生的 action_order 输入。
    pub action_order: u32,
    pub action_id: String,
    pub character_id: String,
    pub priority: Priority,
    pub initiative: i32,
    pub basis: OrderBasis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderBasis {
    Priority,
    Initiative,
    CharacterId,
}

/// 同一份行动集合必得同一排序结果，便于单测与回放比对。
pub fn order_actions(inputs: &[ActionOrderInput]) -> Vec<OrderedAction> {
    let mut sorted = inputs.to_vec();
    sorted.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then_with(|| b.initiative.cmp(&a.initiative))
            .then_with(|| a.character_id.cmp(&b.character_id))
            .then_with(|| a.action_id.cmp(&b.action_id))
    });
    sorted
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            // 用于 ActionOrdered 事件审计：标明与前一项相比的决定性依据。
            let basis = if idx == 0 {
                OrderBasis::Priority
            } else {
                order_basis_between(&sorted[idx - 1], item)
            };
            OrderedAction {
                action_order: idx as u32,
                action_id: item.action_id.clone(),
                character_id: item.character_id.clone(),
                priority: item.priority,
                initiative: item.initiative,
                basis,
            }
        })
        .collect()
}

/// 返回每对相邻行动的实际决胜依据，供 ActionOrdered 事件记录。
pub fn order_basis_between(a: &ActionOrderInput, b: &ActionOrderInput) -> OrderBasis {
    if a.priority != b.priority {
        OrderBasis::Priority
    } else if a.initiative != b.initiative {
        OrderBasis::Initiative
    } else {
        OrderBasis::CharacterId
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<ActionOrderInput> {
        vec![
            ActionOrderInput { action_id: "force_door".into(), character_id: "R03".into(), priority: Priority::Acquire, initiative: 9 },
            ActionOrderInput { action_id: "wait".into(), character_id: "R01".into(), priority: Priority::Wait, initiative: 8 },
            ActionOrderInput { action_id: "strike".into(), character_id: "R02".into(), priority: Priority::Lethal, initiative: 10 },
            ActionOrderInput { action_id: "force_door".into(), character_id: "R01".into(), priority: Priority::Acquire, initiative: 8 },
            ActionOrderInput { action_id: "observe".into(), character_id: "R01".into(), priority: Priority::Recon, initiative: 8 },
        ]
    }

    #[test]
    fn priority_then_initiative_then_id() {
        let ordered = order_actions(&sample());
        let seq: Vec<(&str, &str)> = ordered
            .iter()
            .map(|o| (o.action_id.as_str(), o.character_id.as_str()))
            .collect();
        assert_eq!(
            seq,
            vec![
                ("strike", "R02"),          // lethal 最高
                ("force_door", "R03"),      // acquire, initiative 9
                ("force_door", "R01"),      // acquire, initiative 8
                ("observe", "R01"),         // recon
                ("wait", "R01"),            // wait
            ]
        );
        assert_eq!(ordered[0].action_order, 0);
    }

    #[test]
    fn tie_on_priority_and_initiative_uses_character_id() {
        let inputs = vec![
            ActionOrderInput { action_id: "a".into(), character_id: "R03".into(), priority: Priority::Move, initiative: 8 },
            ActionOrderInput { action_id: "b".into(), character_id: "R01".into(), priority: Priority::Move, initiative: 8 },
        ];
        let ordered = order_actions(&inputs);
        assert_eq!(ordered[0].character_id, "R01");
        assert_eq!(ordered[1].character_id, "R03");
        assert_eq!(order_basis_between(&inputs[0], &inputs[1]), OrderBasis::CharacterId);
    }

    #[test]
    fn order_is_invariant_under_input_permutation_and_100_repeats() {
        let base = order_actions(&sample());
        let mut reversed = sample();
        reversed.reverse();
        assert_eq!(order_actions(&reversed), base);
        for _ in 0..100 {
            assert_eq!(order_actions(&sample()), base);
        }
    }
}
