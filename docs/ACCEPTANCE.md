# 验收索引（ACCEPTANCE.md）

完整 54 条原文见 `docs/CHECKLIST_54.md`（规格第 16 章）；阶段归属见规格 14.1.1。

## P1 已覆盖（自动化，断网）

| 项 | 测法 | 状态 |
|---|---|---|
| 3 部分 / 18 / 19 | `data/` 全量 schema 校验；Core 断网单测；价格表来自外部 `constants.json` | 已通过（19 tests，P1 实测） |
| 21（部分） | `attr_modifier_table_matches_spec_5_2`、`attr_modifier_table_and_check_3d6` | 已通过 |
| 22（部分） | `conflict_order_is_deterministic_100_repeats` | 已通过 |
| 43（部分） | `dice_derivation_is_independent_of_arrival_order` | 已通过 |

## P2 已覆盖（自动化，断网）

命令：`cargo test --workspace --offline`（Core 18 个单元测试 + 13 个集成测试 = 31 passed，0 failed）。

| 项 | 对应测试 / 纯函数 | 状态 |
|---|---|---|
| 3（Core 规则单测） | `p2_acceptance_3_price_table_and_check_chain_deterministic`、`check::tests::*`、`price::tests::*` | 已通过 |
| 20（Core 事件链完整性） | `p2_acceptance_20_event_chain_is_replayable`、`event::audit_action_chain` | 已通过（Engine 端日志回放待 P3） |
| 21（5.2 修正映射与边界） | `p2_acceptance_21_attr_skill_equipment_bounds_and_caps` | 已通过 |
| 22（5.6 冲突排序） | `p2_acceptance_22_conflict_order_same_door_100_repeats` | 已通过 |
| 42（阶段时限纯计算） | `p2_acceptance_42_stage_deadlines_and_timeout_truncation`、`budget::effective_request_timeout` | 已通过（Engine 端实际超时收尾待 P3） |
| 43（5.6.1 骰子派生） | `p2_acceptance_43_dice_derivation_100_repeats_and_check_id_separation` | 已通过 |
| 44（预算计算与计数分离） | `p2_acceptance_44_budget_logical_vs_request_attempts`、`budget::reserve_attempt` | 已通过（Engine 端实际并发预占待 P3/P5） |

## P3 已覆盖（自动化，断网）

命令：`cargo test --workspace --offline`（Core 19 单元测试 + Core 13 集成测试 + Engine 12 集成测试 = **44 passed，0 failed，0 warning**）。

| 项 | 对应自动化测试 | 状态 |
|---|---|---|
| 4 | `p3_acceptance_4_three_roles_auto_run_and_settle` | 已通过 |
| 5 | `p3_acceptance_5_worlds_and_scenes_defined_by_json_only` | 已通过 |
| 6 | `p3_acceptance_6_action_must_be_in_scene_action_set` | 已通过 |
| 23 | `p3_acceptance_23_wait_observe_and_two_invalid_actions_fallback` | 已通过 |
| 28 | `p3_acceptance_28_communication_before_action` | 已通过 |
| 36 | `p3_acceptance_36_dynamic_precondition_recheck`（失败与成功两条分支） | 已通过 |
| 37 | `p3_acceptance_37_no_late_reaction_in_resolve` | 已通过 |
| 40 | `p3_acceptance_40_event_correlation_and_chain_replay` | 已通过 |
| 45 | `p3_acceptance_45_phase_enum_and_transitions` | 已通过 |
| 46 | `p3_acceptance_46_fact_mutation_whitelist` | 已通过 |
| 50（自动化部分） | `p3_acceptance_50_review_readonly_and_private_isolation`；UI 开合留 P7 手测 | 已通过（自动化） |
| 54 | `p3_acceptance_54_world_end_priority` | 已通过 |

P2 行内依赖 Engine 运行时的回填：

- 20（Engine 端日志回放）：`p3_acceptance_40` 对所有含 `CheckResolved` 的 `correlation_id` 调 `audit_action_chain`，全部为空。
- 42（Engine 端阶段时限记录）：`StageDeadlineRecord` 在 `run_call_stage` 每阶段记录 25/25/35 秒与截断后超时；实际超时收尾留 P5。
- 44（Engine 端预算双计数）：`RunReport.final_state.logical_calls` 与 `request_attempts` 分离，CLI seed=42 实测 `logical_calls=39 / request_attempts=74`；3 路并发预占与迟到丢弃留 P5。

CLI 实跑原始输出（Linux 断网；Windows PowerShell 包装未在 Windows 实跑，仍为 `not_verified`）：

```text
$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out /tmp/mgs_5_a.jsonl
world_id=W01 seed=5 provider=fixture
round=3 phase=world_end
world_end_reason=world_cleared
dropped_reasons=[]
events=47 log_sha256=3e114c3a111f1cea105c4b13fcade5c1a0db3d7b385fd3faa22b5d7814fdf580
logical_calls=12 request_attempts=20 rejected_actions=0
log_file=/tmp/mgs_5_a.jsonl

$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 42 --provider fixture --out /tmp/mgs_42_a.jsonl
world_id=W01 seed=42 provider=fixture
round=12 phase=world_end
world_end_reason=round_limit_reached
dropped_reasons=[]
events=133 log_sha256=4bdab12bd9c045f854d89a88d30abed443b27bff0c144c598cdd9471df4b209d
logical_calls=39 request_attempts=74 rejected_actions=1
log_file=/tmp/mgs_42_a.jsonl
```

同 seed 重复运行两次，日志 SHA-256 完全一致（seed 5 与 seed 42 均一致）。

## P4 已覆盖（自动化，断网）

命令：`cargo test --workspace --offline`（Core 19 单元测试 + Core 13 集成测试 + AI 5 集成测试 + Engine P3 12 集成测试 + Engine P4 3 集成测试 = **52 passed，0 failed，0 warning**）。

| 项 | 对应自动化测试 | 状态 |
|---|---|---|
| 14（非法结构化输出有限重试后安全拒绝） | `p4_acceptance_14_bad_json_twice_is_safely_rejected`、`p4_acceptance_14_engine_invalid_output_correction_then_safe_reject`、`p4_output_validation_categories`、`p4_failure_categories_and_recording_redaction` | 已通过 |
| 32（fixture 身份与版本校验，不回退 live） | `p4_acceptance_32_fixture_identity_mismatch_never_calls_live`、`p4_acceptance_32_engine_fixture_miss_never_calls_live` | 已通过 |
| 33（同 fixture/存档/种子/版本重复运行哈希一致） | `p4_acceptance_33_record_live_then_fixture_replay_determinism`（先录制、再连续回放两次，事件日志哈希与世界状态快照完全一致） | 已通过 |
| 47（上下文按 6.1 顺序裁剪，输入 ≤ 3000 tokens） | `p4_acceptance_47_context_trim_budget_and_never_trim_protected`（含五段顺序、system FromFile、角色卡/动作集/可见信息/私聊原文永不裁） | 已通过 |

P4 收尾发现并修复的隐私缺陷（7.2 / 7.3）：`EventBuilder::to_jsonl()` 原实现输出含 private 的全部事件，已改为只输出公开日志；新增 `review_jsonl()` 供主神复盘只读视图。`p3_acceptance_40` 与 `p4_acceptance_33` 同步校验公开日志不含 `PRIVATE_SECRET_92831`。

CLI 实跑原始输出（P4 修订后 Linux 断网，含公开日志隐私校验）：

```text
$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out /tmp/mgs_p4_5.jsonl
world_id=W01 seed=5 provider=fixture
round=3 phase=world_end
world_end_reason=world_cleared
dropped_reasons=[]
events=47 log_sha256=3e114c3a111f1cea105c4b13fcade5c1a0db3d7b385fd3faa22b5d7814fdf580
logical_calls=12 request_attempts=20 rejected_actions=0
log_file=/tmp/mgs_p4_5.jsonl

$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 42 --provider fixture --out /tmp/mgs_p4_42.jsonl
world_id=W01 seed=42 provider=fixture
round=12 phase=world_end
world_end_reason=round_limit_reached
dropped_reasons=[]
events=133 log_sha256=4bdab12bd9c045f854d89a88d30abed443b27bff0c144c598cdd9471df4b209d
logical_calls=39 request_attempts=74 rejected_actions=1
log_file=/tmp/mgs_p4_42.jsonl

$ grep -c 'PRIVATE_SECRET_92831' /tmp/mgs_p4_5.jsonl
0
```

`refixture` 确认闸门原始输出：

```text
$ cargo run --offline -q -p maingodspace-ai --bin refixture -- --from-live
refixture 失败：必须同时显式传入 --from-live 与 --confirm 才会重录（会产生 API 费用）
rc=2
```

## 验收 2 状态

- 底层命令 `cargo run --offline -p maingodspace-engine -- --world W01 --seed 42 --provider fixture` 已在 Linux 实跑通过。
- `scripts/run-engine.ps1` / `scripts/run-engine.cmd` 已实现并透传参数，Windows PowerShell 实跑仍标 `not_verified`（沙箱无 Windows / pwsh）。

## 后续阶段

P5–P8 其余逐项验收在对应阶段实际运行后填写原始输出，未运行不得标「已通过」。
