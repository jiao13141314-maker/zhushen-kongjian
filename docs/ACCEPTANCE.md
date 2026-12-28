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

## P5 已覆盖（自动化，断网）

命令：`cargo test --workspace --offline`（AI 5 集成测试 + Core 19 单元测试 + Core 13 集成测试 + Engine P3 12 集成测试 + Engine P4 3 集成测试 + Engine P5 9 集成测试 = **61 passed，0 failed，0 warning**）。

| 项 | 对应自动化测试 | 状态 |
|---|---|---|
| 8（私聊正文只对双方和主神复盘可见） | `p5_acceptance_8_private_body_only_visible_to_participants_and_review`（公开日志 / 第三方 / 已读未回应审计隔离，双方与复盘可见） | 已通过 |
| 13（单角色 API 报错不影响其他角色） | `p5_acceptance_13_single_provider_error_isolated_from_other_roles`（`ParallelDecisionSource` 注入 provider 500） | 已通过 |
| 24（3 路并发发出、时间戳差 < 2 秒、整回合 ≤ 90 秒） | `p5_acceptance_24_three_roles_dispatched_concurrently_within_90s`（Condvar 三路同步屏障 + `WallClock` 实测） | 已通过 |
| 29（私聊回应最多一次、最多两条消息） | `p5_acceptance_29_private_reply_at_most_once_and_no_third_message`（单聊一问一答、多条私聊只回应 1 条、其余已读未回应不通知发送方、非法回应写 `CommunicationRejected`） | 已通过 |
| 30（三类调用预算与未触发回应不虚增） | `p5_acceptance_30_call_budget_covers_three_stages_without_phantom_reply_calls` | 已通过 |
| 31（90 秒截止取消未完成请求、已完成提交不重复） | `p5_acceptance_31_round_deadline_cancels_pending_without_duplicate_submission` | 已通过 |
| 35（absolute 底线强校验，strong/soft 保留权衡，exception 留痕） | `p5_acceptance_35_absolute_boundary_enforced_with_replacement_and_exception_log`（`BoundaryViolation`、一次替代行动、`exception_applied` 留痕、strong 不硬拦） | 已通过 |
| 52（并发预占不超上限、迟到丢弃写 `AIRequestLate`） | `p5_acceptance_52_concurrent_reservation_and_late_response_drop`（3 路迟到 36s 响应，超 1 秒，计入 token 但不改状态、不计 `logical_calls`） | 已通过 |
| 53（token 硬顶降级、null 不误触发） | `p5_acceptance_53_token_hard_cap_degrades_and_null_never_triggers`（输入 3000 / 输出 800 触顶，默认 null 正常跑通） | 已通过 |

P2 行内依赖 Engine 运行时的回填：

- 42（Engine 实际超时收尾）：`run_call_stage` 每轮按阶段/整回合截止取消未完成请求并写 `AIRequestTimedOut` / `AIRequestCancelled`，由 P5 验收 31 与 52 覆盖。
- 44（Engine 实际并发预占）：请求发出前一次性原子预占 `request_attempts`，由 P5 验收 30 与 52 覆盖。

CLI 实跑原始输出（P5 实现后 Linux 断网；默认脚本按 R03 absolute 底线调整，见 `docs/DECISIONS.md` D-003）：

```text
$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out /tmp/mgs_p5_final_5.jsonl
world_id=W01 seed=5 provider=fixture
round=4 phase=world_end
world_end_reason=world_cleared
dropped_reasons=[]
events=82 log_sha256=04d52fcca0ca4b1e4fbc8f377c9e2d3132e8dab6209015fa0f9ecb8752e8c054
logical_calls=15 request_attempts=26 rejected_actions=0
input_tokens=0 output_tokens=0 late_drops=0 timed_out=0 cancelled=0
max_dispatch_span_ms=0
log_file=/tmp/mgs_p5_final_5.jsonl

$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 42 --provider fixture --out /tmp/mgs_p5_final_42.jsonl
world_id=W01 seed=42 provider=fixture
round=12 phase=world_end
world_end_reason=round_limit_reached
dropped_reasons=[]
events=207 log_sha256=9c4eff63b50c034bf136f5e05a2f79055ed227efbd3b1aeb8bc69bcf2c3a81c5
logical_calls=39 request_attempts=74 rejected_actions=4
input_tokens=0 output_tokens=0 late_drops=0 timed_out=0 cancelled=0
max_dispatch_span_ms=0
log_file=/tmp/mgs_p5_final_42.jsonl

$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --wall-clock --out /tmp/mgs_p5_wall.jsonl
world_id=W01 seed=5 provider=fixture
round=4 phase=world_end
world_end_reason=world_cleared
dropped_reasons=[]
events=82 log_sha256=ee3158e144eae75df479f14698fb91beb1cf5f6be7c7adef0ba7abbee5fc563d
logical_calls=15 request_attempts=26 rejected_actions=0
input_tokens=0 output_tokens=0 late_drops=0 timed_out=0 cancelled=0
max_dispatch_span_ms=0
log_file=/tmp/mgs_p5_wall.jsonl

$ grep -c 'PRIVATE_SECRET_92831' /tmp/mgs_p5_final_5.jsonl
0
```

`--wall-clock` 使用 `ParallelDecisionSource` 真并发发出，第 1 回合通信阶段 3 条 `AIRequestDispatched` 的 `dispatched_at_ms` 一致（差 0ms < 2000ms）；默认 VirtualClock 模式保证同 seed 日志哈希可重复。

## P6 已覆盖（自动化，断网）

命令：`cargo test --workspace --offline`（AI 5 + Core 19 单元 + Core 13 集成 + Engine P3 12 + Engine P4 3 + Engine P5 9 + Engine P6 6 = **67 passed，0 failed，0 warning**）。

| 项 | 对应自动化测试 | 状态 |
|---|---|---|
| 15（存档关闭后仍存在并继续读取） | `p6_acceptance_15_save_roundtrip`（双槽轮换、无 .tmp 残留、首字段 schema_version、单文件资产状态、快照重建与 `--resume` 空跑不改判） | 已通过 |
| 39（旧世界使用开局锁定的数据版本） | `p6_acceptance_39_world_data_version_lock`（只改价格不改版本字符串亦检出 `snapshot_hash` 变化并拒绝加载，禁止自动套用最新版） | 已通过 |
| 41（双槽写入校验与损坏恢复） | `p6_acceptance_41_save_slot_recovery`（半截 JSON / 校验和篡改均给出坏文件、错误类型与可恢复槽位；`recover_slot` 只改 manifest 不覆盖唯一有效备份） | 已通过 |
| 51（濒死弹窗强杀重启、游标续算与决策幂等） | `p6_acceptance_51_resume_idempotent`（两人同回合濒死、首弹干预后 `CrashAfterSave`，重启从 `AwaitingIntervention` + `pending_prompts` + `resolve_cursor` 续跑；HP/神力/干预次数不重复变化，重复 `decision_id` 写 `DuplicateDecisionIgnored`） | 已通过 |
| 12.1 加载校验顺序与日志截断 | `p6_load_validation_order_and_log_tail_truncated`（schema_version → manifest → 校验和 → save_seq → phase 枚举；`LogTailTruncated` 记录截断行数与最大 save_seq，状态重建只读存档） | 已通过 |
| 12.1 resolve 游标追加写盘 | `p6_resolve_cursor_checkpoint_per_action`（每次落盘 save_seq +1、槽严格轮换、写入次数覆盖游标追加） | 已通过 |

CLI 实跑原始输出（Linux 断网；带 `--save-dir` 时每次落盘按 12.1 使 save_seq +1，故日志哈希与 P5 无落盘模式不同；同 seed 存档 + 同 fixture 续跑哈希一致）：

```text
$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir /tmp/mgs_p6_save --out /tmp/mgs_p6_5.jsonl
world_id=W01 seed=5 provider=fixture
round=4 phase=world_end
world_end_reason=world_cleared
dropped_reasons=[]
events=82 log_sha256=08c82c10f37a1f81b5466a66ea1ccbdad1d4f09e96cfbd8c65d56c2c82109922
logical_calls=15 request_attempts=26 rejected_actions=0
input_tokens=0 output_tokens=0 late_drops=0 timed_out=0 cancelled=0
max_dispatch_span_ms=0
save_dir=/tmp/mgs_p6_save save_writes=36 active_slot=slot_B save_seq=37
log_file=/tmp/mgs_p6_5.jsonl

$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir /tmp/mgs_p6_save --resume --out /tmp/mgs_p6_resume.jsonl
world_id=W01 seed=5 provider=fixture
round=4 phase=world_end
world_end_reason=world_cleared
dropped_reasons=[]
events=82 log_sha256=08c82c10f37a1f81b5466a66ea1ccbdad1d4f09e96cfbd8c65d56c2c82109922
logical_calls=15 request_attempts=26 rejected_actions=0
input_tokens=0 output_tokens=0 late_drops=0 timed_out=0 cancelled=0
max_dispatch_span_ms=0
save_dir=/tmp/mgs_p6_save save_writes=0 active_slot=none save_seq=0
log_file=/tmp/mgs_p6_resume.jsonl

$ cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 42 --provider fixture --save-dir /tmp/mgs_p6_save42 --out /tmp/mgs_p6_42.jsonl
world_id=W01 seed=42 provider=fixture
round=12 phase=world_end
world_end_reason=round_limit_reached
dropped_reasons=[]
events=207 log_sha256=3283fd4267ff7906d495b5332b6f2e30fbc93df59710eff2bbb0694f6961e1ee
logical_calls=39 request_attempts=74 rejected_actions=4
input_tokens=0 output_tokens=0 late_drops=0 timed_out=0 cancelled=0
max_dispatch_span_ms=0
save_dir=/tmp/mgs_p6_save42 save_writes=106 active_slot=slot_B save_seq=107
log_file=/tmp/mgs_p6_42.jsonl

$ ls -1 /tmp/mgs_p6_save
events.jsonl
manifest.json
review.jsonl
slot_A.json
slot_B.json

$ grep -c PRIVATE_SECRET_92831 /tmp/mgs_p6_5.jsonl
0
```

## 验收 2 状态

- 底层命令 `cargo run --offline -p maingodspace-engine -- --world W01 --seed 42 --provider fixture` 已在 Linux 实跑通过。
- `scripts/run-engine.ps1` / `scripts/run-engine.cmd` 已实现并透传参数，Windows PowerShell 实跑仍标 `not_verified`（沙箱无 Windows / pwsh）。

## P7 已覆盖（自动化，断网）

- 全量：`cargo test --workspace --offline` → **76 passed, 0 failed, 0 warning**（P6 67 个既有测试全绿，P7 新增 `apps/engine/tests/engine_p7.rs` 9 个测试全绿）。
- 桌面原生会话 `apps/desktop/src-tauri/src/session.rs` 在隔离临时 crate 中通过真实类型检查与与 Engine 联动冒烟测试（`desktop_session_drives_engine_and_rebuilds_readonly_view`：seed 5 跑至 `world_end`，只读重建 `UiView`，3 名角色、7 个干预条目、金库 1000、`save_remaining_clock()` 无错误，1.71s 通过）。

| 验收项 | 测试 / 证据 | 状态 |
|---|---|---|
| 9 空投扣费与客观痕迹 | `p7_acceptance_9_air_drop_deducts_and_leaves_trace`（30 神力、1 次额度、`air_drop_trace`、不进背包、非法物品拒绝不扣费） | 已通过 |
| 10 奖励二次确认与显示代价 | `p7_acceptance_10_reward_requires_confirmation_and_shows_price`（120 神力、未确认不扣费、异常现象不含「主神」） | 已通过 |
| 11 / 12 / 49 免死额度与超时 | `p7_acceptance_11_12_26_49_death_override_quota_and_timeout`（HP 保留 1、扣 100、他人只见「他被什么东西拽回来了」、按 `character_id` 排队、60 秒超时、第 3 次后入口置灰且不再弹窗） | 已通过 |
| 17 / 27 架构与同进程直连 | `p7_acceptance_17_27_architecture_no_second_process_and_core_independent`（桌面直接链接 `maingodspace-engine`、无子进程/本地回环、Core 无桌面依赖） | 已通过 |
| 25 / 34 神力账本与结算一次 | `p7_acceptance_25_and_34_treasury_math_and_settlement_once`（1000→1200→1100/800/100、不重复返还、`vault - run_available = 300`） | 已通过 |
| 26 免死队列逐个弹窗 | 同上（`queue_position` 1→2、`queue_size=2`） | 已通过 |
| 46 改写事实白名单 | `p7_acceptance_46_fact_mutation_whitelist_and_rejections`（`WorldFactChanged`、公开可见性、不可变/未发现/越权值/不存在场景拒绝、非事实字段标 mutable 拒绝加载） | 已通过 |
| 9.2 重掷窗口与次数 | `p7_reroll_window_keeps_old_check_and_charges_once`（保留原 `CheckResolved`、追加 `re_roll_index=1`、扣 40 与 1 次额度） | 已通过 |
| 8 三栏只读投影与复盘三档 | `p7_ui_projection_and_review_readonly_filters` + 前端 `npm run build`（公开日志不含 `PRIVATE_SECRET_92831`，复盘含私聊全文，第三方与公开不可见） | 已通过 |
| 阶段边界指令队列 | `p7_player_command_sink_executes_at_stage_boundary`（UI 提交意图，Engine 统一裁定、扣费并落盘） | 已通过 |

原始输出（Linux 断网）：

```text
$ cargo test --workspace --offline
running 5 tests  -> 5 passed; 0 failed
running 19 tests -> 19 passed; 0 failed
running 13 tests -> 13 passed; 0 failed
running 12 tests -> 12 passed; 0 failed
running 3 tests  -> 3 passed; 0 failed
running 9 tests  -> 9 passed; 0 failed
running 6 tests  -> 6 passed; 0 failed
running 9 tests  -> 9 passed; 0 failed  # apps/engine/tests/engine_p7.rs
合计 76 passed, 0 failed, 0 warning

$ cd apps/desktop && npm run build
> tsc --noEmit && vite build
✓ 40 modules transformed.
dist/index.html                   0.32 kB │ gzip:  0.25 kB
dist/assets/index-CeLCZmqG.css    8.17 kB │ gzip:  2.21 kB
dist/assets/index-BmHIxaN5.js   165.07 kB │ gzip: 53.86 kB
✓ built in 549ms

$ CARGO_TARGET_DIR=/workspace/target cargo test --manifest-path <临时会话检查 crate> --offline --test session_smoke
test desktop_session_drives_engine_and_rebuilds_readonly_view ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s
```

### 未验证项（如实标注）

- **Tauri 2 Windows 构建与 EXE 双击启动**：`not_verified`。Linux 沙箱执行 `cargo check` 于 `apps/desktop/src-tauri` 时在 `javascriptcore-rs-sys` 依赖处失败：`Package 'javascriptcoregtk-4.1' was not found in the pkg-config search path`。按 D-001 不切栈，需 Windows + MSVC + WebView2 验证。
- **PowerShell 实跑**：`not_verified`（沙箱无 Windows / pwsh）。

## P8 已覆盖（自动化，断网）

- 全量：`cargo test --workspace --offline` → **88 passed, 0 failed, 0 warning**（P1–P7 的 76 个既有测试全绿，P8 新增 `apps/engine/tests/engine_p8.rs` 9 个测试 + `packages/core/src/progression.rs` 2 个单元测试 + `packages/core/tests/core_pure.rs` 1 个独立纯函数测试）。
- 阶段纪律：P8 只做永久成长与多周目，不回改 P1–P7 的价格、额度、倒计时、提示词、fixture 与规则验收；`data/constants.json`、`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 均未改（见 `docs/DECISIONS.md` D-006）。

| 验收项 | 测试 / 证据 | 状态 |
|---|---|---|
| 16 记忆体继承真实改变属性或技能 | `p8_acceptance_16_inheritance_changes_stats`（死亡角色冻结记忆体且不复活；R03 观察 3→4；`InheritanceApplied` 含来源记忆体、复制内容、改前值、改后值；写入 `inheritance_records`；重复继承拒绝） | 已通过 |
| 11.4 每次只复制 1 项、属性不超上限 5 | `p8_inheritance_skill_and_caps_are_enforced` + `p8_core_recruitment_and_inheritance_are_pure_and_deterministic`（技能 2→3、属性 5 拒绝、已消耗记忆体拒绝、每角色最多 1 次） | 已通过 |
| 11.3 死亡记忆体不是复活 | `p8_acceptance_16_inheritance_changes_stats` + `p8_progression_persists_atomically_and_carries_across_cycles`（`alive=false`、`hp=0`、`MemoryCreated` 标 `is_resurrection=false`） | 已通过 |
| 11.5 / 4.5 招募程序生成与刷新限制 | `p8_recruitment_is_programmatic_and_bounded` + `p8_core_recruitment_and_inheritance_are_pure_and_deterministic`（确定性种子生成 3 候选、属性落在倾向区间、成本 100 扣费、录用写入角色卡并写 `CharacterRecruited`、每局最多刷新 1 次） | 已通过 |
| 4.1.1 / 4.1.2 行为可验证性格与 absolute 底线 | `p8_core_recruitment_and_inheritance_are_pure_and_deterministic`（反例「性格开朗，乐于助人，重视伙伴。」与清空底线均被拒绝；所有候选含 absolute 结构化底线） | 已通过 |
| 11.1 / 11.2 空间等级、天赋槽与效果 | `p8_space_level_talents_and_achievements_follow_counters` + `p8_first_death_exemption_talent_respects_cost_and_once_per_career`（1～5 级配置、计数器与金库驱动升级、2 级 1 槽、T_CHECK_PLUS1 仅作用于持有者 +1、T_FIRST_DEATH_EXEMPTION 扣 100 且 HP=1 跨局仅 1 次） | 已通过 |
| 11.6 成就与进度计数器原子落盘 | `p8_stage_boundary_sink_and_world_end_counter_not_duplicated_on_resume` + `p8_progression_persists_atomically_and_carries_across_cycles`（Engine 结算更新计数器、Core 纯函数判定成就、随双槽快照落盘、续跑不重复累计、跨周目携带一致） | 已通过 |
| 配置合法性 | `p8_progression_config_rejects_illegal_rules`（`copies_per_inheritance ≠ 1`、招募底线非 `absolute` 拒绝加载） | 已通过 |
| 桌面只读成长投影与局间裁定 | `p8_desktop_growth_projection_and_intercycle_command`（`UiView.growth` 1 级投影、Engine 判定 `upgrade.ready`、局间非法指令写 `ProgressionCommandRejected`、合法 `SelectWorld` 写 `CycleStarted`、save_seq 递增） | 已通过 |
| 桌面成长抽屉与真实会话联动 | `apps/desktop` 前端 `npm run build`；隔离 crate 直接编译真实 `session.rs` 并驱动 seed 5 跑至 `world_end`，提交 `UpgradeSpaceLevel` / `Recruit` / `SelectWorld` 均由 Engine 裁定并反映到 `ui_view().growth` | 已通过 |

原始输出（Linux 断网）：

```text
$ cargo test --workspace --offline
running 5 tests  -> 5 passed; 0 failed
running 21 tests -> 21 passed; 0 failed
running 14 tests -> 14 passed; 0 failed
running 12 tests -> 12 passed; 0 failed
running 3 tests  -> 3 passed; 0 failed
running 9 tests  -> 9 passed; 0 failed
running 6 tests  -> 6 passed; 0 failed
running 9 tests  -> 9 passed; 0 failed
running 9 tests  -> 9 passed; 0 failed  # apps/engine/tests/engine_p8.rs
合计 88 passed, 0 failed, 0 warning

$ cargo test --test engine_p8 --offline
running 8 tests
test p8_acceptance_16_inheritance_changes_stats ... ok
test p8_first_death_exemption_talent_respects_cost_and_once_per_career ... ok
test p8_inheritance_skill_and_caps_are_enforced ... ok
test p8_progression_config_rejects_illegal_rules ... ok
test p8_recruitment_is_programmatic_and_bounded ... ok
test p8_space_level_talents_and_achievements_follow_counters ... ok
test p8_progression_persists_atomically_and_carries_across_cycles ... ok
test p8_stage_boundary_sink_and_world_end_counter_not_duplicated_on_resume ... ok
test p8_desktop_growth_projection_and_intercycle_command ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ cd apps/desktop && npm run build
✓ 41 modules transformed.
dist/index.html                   0.32 kB │ gzip:  0.25 kB
dist/assets/index-2osVbwDk.css    8.78 kB │ gzip:  2.31 kB
dist/assets/index-CWRxgJny.js   173.84 kB │ gzip: 56.09 kB
✓ built in 632ms

$ CARGO_TARGET_DIR=/workspace/target cargo test --manifest-path <临时会话检查 crate> --offline
test tests::desktop_session_drives_p8_growth_and_intercycle_adjudication ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s

$ cargo run --offline -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir /tmp/mgs_p8_cli --out /tmp/mgs_p8_cli.jsonl
events=85 log_sha256=b03e0465cf5bac76090a24221cedc4ab2b9ec0c4c9e29fe55415c231b35574dc
save_dir=/tmp/mgs_p8_cli save_writes=36 active_slot=slot_B save_seq=37

$ cargo run --offline -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir /tmp/mgs_p8_cli --resume --out /tmp/mgs_p8_cli_resume.jsonl
events=85 log_sha256=b03e0465cf5bac76090a24221cedc4ab2b9ec0c4c9e29fe55415c231b35574dc
save_dir=/tmp/mgs_p8_cli save_writes=0 active_slot=none save_seq=0
$ sha256sum /tmp/mgs_p8_cli.jsonl /tmp/mgs_p8_cli_resume.jsonl
7e7fd6317074dcb0484ccd39dea3e3307a76441dda37e4d74992e01de674dab6  /tmp/mgs_p8_cli.jsonl
7e7fd6317074dcb0484ccd39dea3e3307a76441dda37e4d74992e01de674dab6  /tmp/mgs_p8_cli_resume.jsonl
```

P8 结算新增 `ProgressCounterUpdated` 与 `AchievementUnlocked` 两类公开事件，故 seed 5 公开日志由 P6/P7 的 82 行变为 85 行；首次与 `--resume` 的哈希完全一致，隐私过滤与重复结算保护不变。

### P8 终态测试与代码质量优化（断网）

| 项目 | 结果 |
|---|---|
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | **0 warning / 0 error**（清零 Core 4 项、AI 5 项、Engine 8 项、测试 5 项共 22 处 Clippy 告警） |
| `cargo test --workspace --offline` | **88 passed, 0 failed, 0 warning**（与优化前一致） |
| `cd apps/desktop && npm run build` | `tsc --noEmit && vite build` 通过，41 modules，503ms |
| 多 seed CLI 首次 / `--resume` 哈希 | seed 5 / 17 / 42 全部一致，且优化前后 3 个 seed 的日志 SHA 完全不变（零语义变化） |
| 公开日志隐私校验 | `grep -c PRIVATE_SECRET_92831` = 0 |
| 桌面会话层隔离 crate 冒烟 | 直接编译真实 `session.rs` 并驱动 seed 5 跑至 `world_end`，局间 `UpgradeSpaceLevel` 原子落盘并推进 `save_seq`，`save_remaining_clock()` 无错误，1.75s |

优化内容（均不改变游戏规则、事件字段或限值）：

1. **Rust 静态质量**：`CheckAttr` 改 `#[derive(Default)]` + `#[default]`；`space_level_def` 省略冗余生命周期；`map_or` → `is_none_or`；移除单元素 `for` 循环；`(n + 3) / 4` → `div_ceil(4)`；`min(5).max(1)` → `clamp(1, 5)`；`&PathBuf` → `&Path`；`and_then(Some(..))` → `map`；`get(...).is_some()` → `contains_key`；`match ... None => return None` → `?`；`vec![...]` → 数组；`len() > 0` → `!is_empty()`；`== false` → `!`；`zip(results.into_iter())` → `zip(results)`；`EventBuilder::push` 与 `run_call_stage` 显式参数签名注明 `#[allow(clippy::too_many_arguments)]`。
2. **Engine 热路径**：移除回合结算中仅用于一次比较的 `before_alive: BTreeMap` 构建与嵌套冗余分支，死亡判定简化为 `c.status.hp <= 0 && !died_this_action.contains(&c.id)`，行为等价且减少每动作一次 Map 分配。
3. **桌面前端**：`App.tsx` 600ms 轮询改为复用在途请求 + 投影签名去重，避免数据未变时全量重渲染；提交后以 `force=true` 立即拉取裁定。`GrowthPanel.tsx` 选项失效时自动回退到 Engine 投影中的合法 ID/倾向，继承名称改为按「属性 / 技能」联动的受控下拉（源自记忆体与目标角色卡），属性与技能以中文片段展示，禁用无有效选项的提交按钮。

### 模拟游玩与问题修复（2026-12-27）

按真实玩家路径驱动桌面会话层跑 seed 5：启动 → 合法空投 `I05` / 改写 `S02:F03` / 非法空投 `I99` → 提前提交升级与招募 → 通关结算 → 升级 2 级 / 激活天赋 / 招募 / 刷新 / 继承 / 选世界 → 从双槽存档恢复。

| 观察 | 结果 |
|---|---|
| 干预裁定 | 空投 30 神力、改写 50 神力均 `Applied` 并写 `InterventionUsed`；非法空投 `I99` 被拒且不扣额度；终局 `interventions_used=2`、`interventions_remaining=1` |
| 提前成长指令 | 运行中 `UpgradeSpaceLevel` 与 `Recruit` 均在阶段边界被 Engine 拒绝（`worlds_cleared` 不足、未到 2 级），写 `ProgressionCommandRejected` |
| 结算与成就 | 第 4 回合通关，`worlds_cleared=1`、`zero_death_times=1` 两项成就解锁，`ProgressCounterUpdated` 去重正常，公开日志隐私过滤为 0 命中 |
| 升级与天赋 | 局间升级 2 级扣 600、激活 `T_CHECK_PLUS1` 绑定 R01，写 `SpaceLevelUp` / `TalentActivated`，`save_seq` 连续递增 |

**发现并修复的问题（D-008）**：升级 2 级后 `vault_balance=320 / run_available=20 / run_spent=80`，再提交招募（成本 100）时抛出 `Err("拒绝写入非法快照：snapshot: 神力三栏不得为负")`，而非正常的 `ProgressionOutcome` 拒绝。根因是本沙箱 `rustc 1.99.1` 下有符号 `saturating_sub` 异常（`20i32.saturating_sub(100) == -80`），仅命中 `progression.rs` 3 处 `i32` 扣减。已改为显式下限钳制并统一前置双账本校验，新增 `p8_progression_never_writes_negative_treasury_on_insufficient_run_available` 回归测试；修复后招募返回 `accepted=false, "神力余额不足以支付招募成本"` 并写 `ProgressionCommandRejected`，三栏保持合法。

**发现的可玩性缺口（未改动，需决策）**：`SelectWorld` 目前只写 `CycleStarted` 事件并持久化永久成长，不重置单局世界状态（`round / phase / characters / scenes / run_available / run_spent / interventions_used / resolve_cursor` 等）。因此玩家在 2 级后 `run_available` 仅剩 100，无法同时完成招募与继承来达成 3 级条件（`inheritance_applied: 1`），也无法真正进入下一周目，形成流程死锁。这属于「新周目初始化」功能补齐而非缺陷修复，涉及角色卡重载、继承记录重放与预算刷新规则，建议下一步单独实现并补验收。

### 未验证项（如实标注）

- **Tauri 2 Windows 构建与 EXE 双击启动 / PowerShell 实跑**：仍为 `not_verified`（沿用 D-001 / D-005 的环境限制说明，P8 未改桌面壳构建链）。
- **桌面端成长抽屉在 Windows Tauri 窗口中的实际渲染与点击**：`GrowthPanel.tsx` 已通过 `tsc --noEmit && vite build` 类型检查与构建，桌面会话层已通过隔离 crate 与 Engine 联动冒烟测试；但 Windows 原生壳构建与 EXE 启动仍未验证，故真实窗口渲染标 `not_verified`（沿用 D-001 / D-007）。

### 应用内下载、安装与自动更新（2026-12-27，D-009）

按用户「继续把把这些功能装上」补齐版本对齐、Tauri 2 updater 插件、前端更新面板与 Windows 打包/发布清单生成。

| 项目 | 结果 |
|---|---|
| `tauri.conf.json` 版本与更新配置 | `version: 0.4.0` 与 `Cargo.toml` / `package.json` 一致；`bundle.createUpdaterArtifacts: true`；`plugins.updater` 含 `pubkey`、`endpoints`、`requireSignedVersion: true`、`windows.installMode: passive` |
| `npx tauri info` 配置解析 | 成功识别 `tauri-plugin-updater 🦀: 2.14.1`、`@tauri-apps/plugin-updater ⱼₛ: 2.14.1` 与完整 App 配置 |
| `cd apps/desktop/src-tauri && cargo fetch` | 依赖解析与下载成功（exit 0） |
| `cd apps/desktop && npm run build` | `tsc --noEmit && vite build` 通过，45 modules（新增 `updater.ts` / `UpdatePanel.tsx`） |
| 签名与公钥验签链路 | `tauri signer generate --ci` 生成密钥对 → `tauri signer sign --app-version 0.4.0` 产出 `.sig` → base64 解码后 `minisign -Vm` 验证通过，签名 trusted comment 含 `version:0.4.0` |
| `cargo test --workspace --offline` / `cargo clippy --workspace --all-targets --offline -- -D warnings` | 与 P8 终态一致，未改 Engine/Core/AI 规则与数据版本锁 |
| `cargo check --offline`（桌面 crate） | 仍失败于 `javascriptcoregtk-4.1` 缺失（Linux 沙箱，沿用 D-001），Windows 原生壳无法在此验证 |

新增/变更文件：

- `apps/desktop/src-tauri/tauri.conf.json`、`apps/desktop/src-tauri/Cargo.toml`、`apps/desktop/src-tauri/src/main.rs`：版本对齐、updater 插件注册与签名配置。
- `apps/desktop/src-tauri/capabilities/default.json`：新增 `core:default` + `updater:default`。
- `apps/desktop/package.json`、`apps/desktop/src/updater.ts`、`apps/desktop/src/components/UpdatePanel.tsx`、`apps/desktop/src/App.tsx`、`apps/desktop/src/styles.css`：前端检查/下载进度/安装/重启与手动下载兜底入口；安装前调用 `api.saveRemainingClock()` 保存倒计时。
- `scripts/build-windows.ps1`、`scripts/generate-latest-json.ps1` / `.cmd`：真实 Tauri 打包（强制签名私钥环境变量、校验 `.sig`）与 `latest.json` 生成。

**未验证项（如实标注）**：Windows MSVC + WebView2 下的 `tauri build`、EXE 双击启动、updater 下载安装与自动重启全流程仍为 `not_verified`；且配置中的公钥为本地验签用示例公钥，正式发布前必须由发布者用 `npm run tauri signer generate` 生成自有密钥对并替换 `plugins.updater.pubkey`，私钥仅通过环境变量提供、严禁入库。

### 桌面原生壳真实编译与自动更新端到端实测（2026-12-27，D-010）

按用户「找一下办法，去测试啊，去网上查一下有没有办法啊」执行：安装 Ubuntu 24.04 的 `libwebkit2gtk-4.1-dev` 等 Tauri 2 Linux 前置库，并参考官方 updater 文档与本地更新服务器做法，完成真实编译、签名打包与端到端更新实测。

| 项目 | 结果 |
|---|---|
| `npx tauri info` | `[✔] Environment`，`webkit2gtk-4.1: 2.52.6`，识别 `tauri-plugin-updater 🦀: 2.14.1` / `@tauri-apps/plugin-updater ⱼₛ: 2.14.1` |
| `cd apps/desktop/src-tauri && cargo check --offline` | **0 error / 0 warning**（修复 `maingodspace-core` 依赖与 `icons/icon.png` 缺失后通过） |
| `npx tauri build --bundles appimage`（`TAURI_SIGNING_PRIVATE_KEY` 指向本地私钥） | 产出 `MainGodSpace_0.4.0_amd64.AppImage`（80.16 MiB）与 `.AppImage.sig`（444 B）；签名 trusted comment 含 `version:0.4.0` |
| 真实 80 MiB 更新包下载与验签 | 0.3.0 客户端从本地服务器请求 `latest.json`，`check()` 返回 `0.4.0 / current 0.3.0`，`download()` 完整接收 84052472 字节并通过公钥验签（含 `requireSignedVersion`） |
| 端到端安装与重启 | 在 `/dev/shm` tmpfs 中，`install()` 完成验签、备份与可执行文件替换，`relaunch()` 成功重启新程序并输出 `MAIN_GOD_SPACE_UPDATER_RELAUNCH_OK`；修复 `tauri-plugin-process` 依赖、插件注册与 `process:default` 权限后 ACL 通过 |
| 全量回归 | `cargo test --workspace --offline` 89 passed / 0 failed；`cargo clippy --workspace --all-targets --offline -- -D warnings` 0 warning；`cd apps/desktop && npm run build` 45 modules 通过 |

实测中修复的 5 个真实缺陷（均已在 D-010 登记）：

1. `apps/desktop/src-tauri/Cargo.toml` 补 `maingodspace-core` 与 `tauri-plugin-process = "2.4.0"`。
2. `apps/desktop/src-tauri/src/main.rs` 注册 `tauri_plugin_process::init()`。
3. `apps/desktop/src-tauri/capabilities/default.json` 补 `process:default` 权限（否则 `relaunch()` 报 ACL 拒绝）。
4. 生成桌面图标集并在 `tauri.conf.json` 的 `bundle.icon` 中包含 `icons/icon.png`（512×512 方形图标），满足 `generate_context!()` 与 AppImage 打包要求。
5. `scripts/build-windows.ps1` 修正签名私钥环境变量：仅提供 `TAURI_SIGNING_PRIVATE_KEY_PATH` 时自动读入并注入 `TAURI_SIGNING_PRIVATE_KEY`（`tauri build` 只认后者），README 同步更新。

**未验证项（如实标注）**：Windows MSVC + WebView2 下的 MSI/NSIS 打包、EXE 双击启动与 Windows 安装器 `installMode: passive` 实跑仍为 `not_verified`（Linux 沙箱无 Windows 工具链）；updater 的检查、下载、验签、安装、重启机制已在 Linux 真实 Tauri 应用中端到端实测通过。

### 真实玩家模拟游玩与桌面窗口复测（2026-12-27，D-011）

按用户「你去模拟游玩一下，顺便看看有没有什么问题」执行：桌面会话层完整路径 seed 5（启动 → 合法空投 `I05` / 改写 `S02:F03` / 非法空投 `I99` → 提前升级与招募拒绝 → 通关 → 升级 2 级 / 激活天赋 / 招募 / 刷新 / 继承 / 选择下一周目世界 → 从双槽存档恢复），并在 Xvfb 虚拟显示中启动真实 `maingodspace-desktop` 窗口，逐项点击「启动 / 永久成长 / 复盘 / 检查更新 / 提交升级指令」核对渲染与裁定反馈。

| 项目 | 结果 |
|---|---|
| 第一周目玩家路径 | 3.47s 通关（round 4/12）；空投 30、改写 50 均 `Applied`，非法 `I99` 与提前成长指令均正常拒绝并写事件；`interventions_used=2`、公开日志隐私过滤为 0 命中 |
| 多周目初始化（修复前） | `SelectWorld W01` 后 `round=4 / phase=world_end / run_available=20 / run_spent=80`，恢复仅 0.04s 直接返回终局快照，无法进入第二周目（上次登记缺口复现） |
| 多周目初始化（修复后） | `SelectWorld W01` 后 `round=1 / phase=broadcast / world_ended=false / run_available=224 (=floor(320×0.7)) / run_spent=0 / interventions_used=0`，等级 2、天赋 `T_CHECK_PLUS1`、计数器 `worlds_cleared=1 / zero_death_times=1` 原样携带；恢复后真实运行 3.46s 通关，`worlds_cleared` 增至 2，证明 `ProgressCounterUpdated` 去重与周目初始化均生效 |
| 升级判定一致性 | `can_upgrade_space` 加入 `run_available`，`GrowthView` 与 `UpgradeSpaceLevel` 共用同一判定，消除 UI 显示「条件已满足」而 Engine 拒绝的偏差 |
| 真实桌面窗口渲染（修复前） | 角色详情「底线」显示 `trade_no_exit` 等对象为 `[object Object]`；「装备」同样为 `[object Object]`；启动瞬间出现「存档损坏：manifest.json 不存在」误导告警 |
| 真实桌面窗口渲染（修复后） | 底线显示 `trade_no_exit（absolute）；shield_other（strong）`，装备显示 `卷尺（I01）、旧手机（I02）`；启动后不再出现存档损坏告警；成长抽屉升级点击、复盘抽屉、更新面板均正常 |
| 全量回归 | `cargo test --workspace --offline` **90 passed / 0 failed**（新增 `p8_select_world_resets_run_state_and_carries_permanent_growth`）；`cargo clippy --workspace --all-targets --offline -- -D warnings` **0 warning**；`cd apps/desktop && npm run build` **46 modules**；`npx tauri build --bundles appimage` 成功产出签名 AppImage 与 `.sig` |

**发现并登记的新问题（未改动，需决策）**：`apply_settlement_income()` 在全项目无调用点，结算从不发放 `constants.json` 中配置的 S/A/B/C 与存活/零死亡奖金，金库只出不进，导致 3 级升级成本 800 永远不可达。规格 10.4.1 未定义 S/A/B/C 客观评级算法，且现有 P6/P7/P8 确定性断言锁定结算后金库数值，须先明确评级口径与断言更新范围后再实施（见 `docs/DECISIONS.md` D-011）。该问题已由 **D-015**（2026-12-27）接入结算并关闭。

### 模拟游玩剧本入库与可玩世界 W02 全链路接入（2026-12-27，D-012）

按用户「写一个个剧本接进去」及「两者都接进去」执行：模拟游玩剧本正式入库为可复跑回归工具，并新增可玩世界剧本 W02「断线的诊疗舱」完成全链路接入。

| 项目 | 结果 |
|---|---|
| W02 数据校验 | `data/worlds/W02.json` 通过 `world.schema.json` 与 `validate_world`；3 场景 `S11 / S12 / S13`、独立事实/动作/物品 `I21`、线索 `c21/c22`、数据驱动 `objective_rules` |
| W02 CLI seed 5 | `run-engine --world W02 --seed 5` 第 7 回合 `world_cleared`，`rejected_actions=0`，`O01/O02` 均完成，两次运行 `log_sha256=8b4667ce9f26432dae15f2f8db1b8fd2bbc46bb0f580b70594c194ba8410d22e` 一致 |
| W01 确定性不变 | `run-engine --world W01 --seed 5` 仍为 85 事件、`log_sha256=3fe93ad77574ec1ce9cba33d24e371e6aa1545830f21c4742a2d4e838cc40421`、round 4 `world_cleared` |
| 跨世界版本锁 | `W01 → W02` 切换后 `active_world_id=W02`，manifest 与快照锁均重算为 W02，新锁 `load_snapshot` 通过；resume 后真实通关 W02，`worlds_cleared` 增至 2、空间等级 2 与天赋保留；`W02 → W01` 反向切换同样通过 |
| 模拟游玩剧本回归 | `scripts/playthrough.sh W01 W02 5` 与 `scripts/playthrough.sh W02 W01 5` 均退出码 0：合法空投/改写 `Applied`、非法空投 `I99` 与提前成长 `Rejected`、通关、升级/天赋、跨世界重锁、恢复后第二周目通关 |
| 绝对底线一致性 | W02 中 R03 在 `forbidden_sign=true` 的 `S12` 执行 `enter_forbidden_area` 被 `R03-B01` 拦截，R01 允许；单测 `w02_absolute_boundary_blocks_r03_from_forbidden_area` 通过 |
| 全量回归 | `cargo test --workspace --offline` **95 passed / 0 failed**（新增 `tests/engine_w02.rs` 5 项，含成长抽屉世界名目录投影）；`cargo clippy --workspace --all-targets --offline -- -D warnings` **0 warning**；`cd apps/desktop && npm run build` **46 modules**；`cd apps/desktop/src-tauri && cargo check --offline` **0 error / 0 warning** |

**仍待决策项（D-011 延续）**：`apply_settlement_income()` 无调用点导致的结算收入未接入问题未改（已由 D-015 接入）；本轮成长序列中升级 2 级后双账本余额不足，招募/刷新按规则拒绝并留痕，属已登记经济死锁的既定表现。Windows MSI/NSIS 打包与安装器实跑仍为 `not_verified`。

### 结算收入接入与 S/A/B/C 评级口径（2026-12-27，D-015）

按用户指令「继续推进」落实 D-011 遗留的结算收入死锁：在 `apply_world_end_progression` 中接入 `compute_settlement` → `apply_settlement_income`，评级与奖金只依赖程序事实与 `constants.settlement`。

| 项目 | 结果 |
|---|---|
| 评级口径 | 中止不发；未通关保底 `failed_or_all_dead_grade`（C=50、无奖金）；通关 S=全部目标+全员存活+零死亡（330）、A=全部目标+全员存活但有死亡记录（200）、B=全部目标或全员存活至少满足其一（230/150/100）、C=其余（50） |
| 新状态字段 | `EngineState.deaths_this_world`：伤害致死、免死额度耗尽、拒答/超时致死均 +1；新周目清零；随快照 `progress.deaths_this_world` 持久化（旧存档缺省 0） |
| 事件留痕 | `ProgressCounterUpdated`（`reason=world_end`）payload 新增 `summary` / `settlement_income` / `settlement{grade,base,all_alive_bonus,zero_death_bonus,amount,paid,all_objectives,all_alive,zero_death}`；不新增事件类型 |
| 新增测试 | `p8_settlement_grades_bonuses_and_idempotency_follow_program_facts`（S/A/B/C/失败/回合耗尽/中止/重复调用矩阵）；`p8_settlement_pays_on_real_world_clear_end_to_end`（真实 W01 seed 5：`world_cleared`、`O01/O02` 全完成、`deaths_this_world=0`、S 级 +330、金库 1330 / 本局可用 1030、仅写 1 条 `world_end` 事件） |
| 受影响的既有断言 | `p6_acceptance_51`（终局保底 C +50：850/550/200）；`p7_acceptance_11_12_26_49`（all_dead：1050；混合：950/650/100）；`p7_reroll_window`（重掷改变走向未通关：1010/710）；`p8_acceptance_16`（C +50 后继承扣 100：950/650） |
| 全量回归 | `cargo test --workspace` **97 passed / 0 failed**；`apps/desktop/src-tauri` `cargo check` **0 error / 0 warning** |
| 版本与安装包 | 版本升至 **0.4.1**（`tauri.conf.json` / `Cargo.toml` / `Cargo.lock` / `package.json` / `UpdatePanel` 默认显示 / `build-windows.ps1` 默认参数）；`build-windows.ps1 -Version 0.4.1` 产出 `MainGodSpace_0.4.1_x64-setup.exe` + `.sig`，`generate-latest-json.ps1` 退出码 0 |
| 规则保护 | `data/*` 零改动，W01/W02 数据与默认脚本不变；确定性回放仍通过（同 seed 两次哈希一致） |

### 安装版可玩性修复：内置 data 资源与默认存档目录（2026-12-27，D-016）

按用户要求「关键是能不能正常游玩」实测 v0.4.1 安装版并修复。

| 项目 | 结果 |
|---|---|
| 问题复现（0.4.1 安装版） | 窗口可启动，点「启动」只建空 `.mgs_save`，三栏空白：安装目录没有 `data/`，`load_data_dir` 失败 |
| 修复 1 | `tauri.conf.json` 增加 `bundle.resources` 把 `data/` 打入 NSIS 安装包；静默安装后 `%LOCALAPPDATA%\MainGodSpace\data\constants.json` 等齐全 |
| 修复 2 | 默认存档目录改为 `%APPDATA%/MainGodSpace/save`（前端留空走后端 `default_save_dir()`） |
| 实测可玩 | 安装 0.4.2 → 点「启动」→ 世界「封锁的旧站」、3 名轮回者（沈九/大宝/阿岚）、世界直播流自动推进至第 4/12 回合 `world_end`、存档 38、金库 1330（S 级 +330）、档案 `slot_A.json / slot_B.json / manifest.json / events.jsonl / review.jsonl` 落盘 |
| 局间交互 | 「永久成长」面板打开正常；提交升级指令获 Engine 裁定：空间 2 级、金库 1330→730、存档 38 |
| 重启恢复 | 结束进程重开 → 勾选「从双槽存档恢复」→ 启动 → 回到 4/12 world_end、存档 38、金库 730 |
| 构建与回归 | `cargo test --workspace --offline` 97 passed / 0 failed；桌面端 `cargo check` 0 error；`build-windows.ps1 -Version 0.4.2` 退出码 0，产出 `MainGodSpace_0.4.2_x64-setup.exe`（3,619,948 B）+ `.sig` |

### 像素直播舞台（2026-12-27，D-017）

按用户要求「战斗画面和剧情变成像素小人、对话用气泡框、战斗也用像素小人」，仅改前端表现层，`data/*` 与引擎零改动。

| 项目 | 结果 |
|---|---|
| 像素舞台 | 320×112 逻辑像素画布（`image-rendering: pixelated`）；6 个场景程序化像素背景（大厅/走廊/库房/前厅/病区/药库），含灯光闪烁、指示灯等细节 |
| 像素小人 | 16×21 手写像素格子；沈九/大孟/阿岚固定配色；头顶血条 + 脚下名牌；阵亡变灰 + 骷髅 |
| 气泡对话 | 公开发言白色气泡；行动意图淡紫「行动」气泡；私聊深紫「私聊」气泡（正文不泄露） |
| 检定/战斗表现 | 骰子卡（各骰点数 + 修正 + 总值/目标 + 成功失败）、出拳前冲、星爆、受击闪白 + 震屏 + 飘字、倒地骷髅、主神干预/世界结算横幅 |
| 分镜回放 | 事件流投影为 25 幕（W01 seed 5 存档），按顺序播放并自动加速追平；重播本局 / 跳到最新 |
| 实机验证 | 安装 0.4.3 → 恢复存档 → 风格/小人/血条/名牌正常；重播逐帧看到大厅气泡「先勘查大厅平面图」、走廊检定卡 `force_door 3 6 4 +5 → 18/17 成功`、行动气泡「我守住走廊」「我取走对讲机」、`take_radio 6 3 1 +4 → 14/14 成功` |
| 文字说明 | 现有 W01/W02 数据没有攻击扣血动作，战斗暂以检定骰子 + 冲击特效呈现；`DamageApplied`/`CharacterDied` 事件已有对应表现（飘字/震屏/倒地） |
| 构建与回归 | `cargo test --workspace --offline` 97 passed / 0 failed；前端 `tsc --noEmit && vite build` 47 modules；`build-windows.ps1 -Version 0.4.3` 退出码 0 |

### 像素画风整体升级（2026-12-27，D-018）

参考 RimTalk / Wagotabi / AI Town / Pixel VN UI / Undertale 风面板后按用户选择仅升级像素画风（不动版式、引擎与 `data/*`）。

| 项目 | 结果 |
|---|---|
| 画布与小人 | 画布 320×128；小人 16×21 → 22×30，含 1px 外轮廓、头发高光、眼白、腮红、衣亮部、裤腿缝、鞋高光；6 个场景背景全部 1px 描边 + 顶部高光 + 墙板/地砖明暗缝 |
| 气泡 | 3px 粗描边 + 硬投影 + 像素阶梯尖角；上沿骑名字牌（沈九 / 沈九 · 行动 / 沈九 · 私聊）；白 / 淡紫 / 深紫三套配色 |
| 其它像素化 | 米色脚下名牌、24×3 血条带描边高光、双层椭圆脚影、直角像素 HUD 牌 / 骰子卡 / 横幅 / 事件条 / 按钮 |
| 实机验证（0.4.4） | 安装→恢复存档→库房舞台正常（两人 + 名牌 + 血条）；重播抓帧见大厅白气泡「先勘查大厅平面图」、淡紫行动气泡「我穿过铁门前往走廊」「我守住走廊」「我取走对讲机」、帧 25 起切到走廊 S02 且仅显示在场两人；HUD 第 1/12→2/12 回合、底栏 3/25→11/25 |
| 构建与回归 | `cargo test --workspace --offline` 97 passed / 0 failed；前端 `tsc --noEmit && vite build` 47 modules；`build-windows.ps1 -Version 0.4.4` 退出码 0；安装包 3,628,900 B sha256 `896296b9…`；`latest-0.4.4.json` 签名与 `.sig` 一致 |

### 战术格盘地图与战斗信息层（2026-12-28，D-019，v0.5.0）

按用户反馈「像素小人 + 气泡框对话 + 地图战斗」补齐表现层，不改 Engine / data / 事件 / 存档。

| 项目 | 结果 |
|---|---|
| 俯视格子战场 | `TacticalBoard.tsx` 320×128 画布、22×9 格；六个场景程序化地板、外墙、道具、灯光、危害格与 POI；像素小人复用原 22×30 sprite 与血条 |
| 世界地图 | 顶部三房链路（旧站：大厅→走廊→库房；诊疗舱：前厅→病区→药库），显示当前/已探索/未探索与角色色点 |
| 战斗读数 | 最近一次公开 `CheckResolved` → 目标引导线 + 骰子条（骰面/修正/总值/目标/成功失败）；先攻序 `2×体魄+观察` 标注「规则推算」；场景 hazards 标成警示格并写名称 |
| 对话气泡 | 最近公开 `CommunicationSent` 或 `ActionSubmitted` 贴角色头顶（发言/行动配色）；原「剧情回放」tab 保留所有旧舞台与逐幕气泡 |
| 界面文案 | 阶段名中文（`phaseLabel`），顶栏 `V0.5 · 战术地图`；版本号 0.5.0 |
| 验证 | `tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed；Playwright/Edge 注入 3 角色 + 9 条 mock UiView 事件验证默认地图、目标线、检定条、先攻序与切回剧情回放 |
| 范围边界 | 未改 `data/*`/引擎/事件/存档；没有新增敌人、攻击动作或伤害规则。当前战斗仍以既有检定事件为事实来源；Windows 安装包本轮未重打 |

### 元气骑士式地牢战斗 HUD（2026-12-28，D-020，v0.6.0）

> **D-021 已更正**：左上角色 HUD、换人/回放圆钮、地图血条已撤掉；现行版本以主神视角直播字幕为准。

参考 [Soul Knight Wiki HUD](https://soul-knight.fandom.com/wiki/HUD) 的界面层级：左上血量/能量，右上资源与小地图，右下大按钮；不改实时战斗玩法。

| 项目 | 结果 |
|---|---|
| 左上角色状态 | 像素头像 + 红色 `♥` 血格（按 max_hp 显示，失去的血格变暗）+ 蓝色「意志」属性条；切换角色同步 HUD |
| 房间与 HUD | 走廊左右端出现带暖光的门；右上神力（`run_available`）与「回合 · 中文阶段 · 场景」牌；原来的顶部血条占位替换为地牢 HUD |
| 选中与按钮 | 点击角色名牌或「换人」更新 `selectedCharacter`，名册高亮和左栏详情同步；右下「回放」切回 PixelStage；未虚构攻击键/技能 |
| 测试 | `tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed；Playwright mock UiView 截图 + 点击换人验证（沈九 → 大孟） |
| 边界 | 仍无真实敌人/攻击/伤害规则；未改 Engine / data / 事件 / 存档；Windows 安装包未重打 |

### 主神视角世界直播修正（2026-12-28，D-021，v0.6.1）

| 项目 | 结果 |
|---|---|
| 撤销 | 移除 D-020 左上角色心形血量/意志条/头像、`换人`/`回放`圆钮、地图及 PixelStage 的小人血条；角色血量只在左栏名册 |
| 观察者标识 | 左上「主神视角 · 场景」，右上「世界直播 LIVE · 第 n/m 回合 · 中文阶段」，「世界直播 / 剧情回放」tab |
| 现场字幕 | 地图下方 `.god-caption`：最近公开 CommunicationSent/ActionSubmitted（带角色名），无事件时退回 visible_information；不写状态 |
| 保留 | 房间地图、门、POI 目标格、检定引导线/骰子条、先攻序、对话气泡、剧情回放 |
| 验证 | `tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed；Playwright mock UiView 断言地图无 `.sk-vitals`，文本含主神视角/世界直播 LIVE/现场字幕 |
| 截图 | `docs/assets/v0.6.1-god-live.png`；边界同前，不改 Engine/data/事件/存档，安装包未重打 |

### 主神模拟器2式沉浸直播（2026-12-28，D-022，v0.7.0）

| 项目 | 结果 |
|---|---|
| 大画幅地图 | 画布 320×176、22×12 格，`aspect-ratio: 320 / 176`；场景门/角色站位随新地图高度调整，地图视觉高度约 290→400px |
| 叙事直播 | 新 `narrative.ts`：公开 CommunicationSent / ActionSubmitted / CheckResolved / DamageApplied / CharacterDied / ItemGranted / WorldFactChanged / WorldAdvanced / InterventionUsed / WorldEnded 等转成自然段；取最近 5 条，最新高亮 |
| 原始日志 | 原事件流收进默认闭合 `<details className="raw-stream">`，点开仍可逐条展开；不再占据直播主场 |
| 保留 | D-021 的主神视角/LIVE 标识、无角色 HUD、无地图血条、血量仅左栏、地图/气泡/检定/先攻/剧情回放 |
| 验证 | tsc / vite build（48 modules）/ cargo test 97 passed；Playwright mock 验证 `.god-story` 5 条、`.raw-stream` 默认闭合；截图 `docs/assets/v0.7-live-feed.png` |
| 边界 | 不改 Engine / data / 事件 / 存档；没有真实敌人/攻击/伤害规则；安装包未重打 |

### 专注直播模式（2026-12-28，D-023，v0.8.0）

| 项目 | 结果 |
|---|---|
| 默认专注 | `focusMode` 默认 true；左栏压成 116px 窄条（首字头像 / 姓名 / 生命数值 / 小血条）；右侧 InterventionPanel 不渲染，顶栏「主神干预」按钮展开 |
| 中间直播 | 隐藏 pane-head、tab、检定条、先攻条、scene-card、原始事件；只留三房世界条 + 1080×643.78 的大地图 + 5 条 `.god-story` 叙事 |
| 切回控制台 | 「主神干预」→ 三栏恢复、`.focus-live=0`、出现「专注直播」；再点回 focus |
| 验证 | tsc / vite 48 modules / cargo 97 passed；Playwright mock 验证 focus 类、map 1080×643.78、strip/raw 隐藏、panel 切换；截图 `docs/assets/v0.8-focus-live.png` |
| 边界 | 不改 Engine / data / 事件 / 存档；无真实敌人/攻击/伤害；安装包未重打 |

### 文字版直播（2026-12-28，D-024，v0.9.0）

| 项目 | 结果 |
|---|---|
| 专注默认为文字版 | `focus` 分支只渲染 `TextLive`，不挂载 TacticalBoard/PixelStage、不跑画布 RAF；主神干预展开旧三栏（像素地图仍在完整控制台保留） |
| 文字直播 | 标题世界名·场景 + 回合/阶段；visible_information 一行；「直播字幕」最近 14 条 `buildStory` 文本，最新 16px 高亮，旧条暗色；底部自动滚动；920px 阅读宽度 |
| 保留 | 116px 窄名册（血量只在左栏）、顶栏主神干预/专注直播切换，「主神干预」不驱动重绘 |
| 验证 | tsc / vite 50 modules / cargo 97 passed；Playwright：focus 初始 text-live=1 tac-board=0 pane-right=0，干预后 text-live=0 tac-board=1 panel=1，返回 text-live=1 tac-board=0；截图 `docs/assets/v0.9-text-live.png` |
| 边界 | 不改 Engine / data / 事件 / 存档；无真实敌人/攻击/伤害；安装包未重打 |

### 轮回者经济：名单 / 个人点数 / 商店（2026-12-28，D-025，v0.10.0）

| 项目 | 结果 |
|---|---|
| 主神选出战名单 | 开局 `roster_preview` 勾选 + `participant_ids`；周目间 `select_world` 携带 participant_ids；`lineup` 入快照 progress；旧存档默认全员 |
| 个人点数 | `CharacterCard.personal_points`：只发出战者，S/A/B/C = 100/80/60/40；与神力 treasury 独立；`PersonalPointsAwarded` 事件 |
| 商店 | `data/shop.json` 五件：勘测镜/撬棍/绝缘手套/幸运护符/强心针；装备并入 `3D6` 修正，强心针 max_hp+2；`SHOP_*` 跨周目保留 |
| AI 消费 | `auto_shop` 仅在 world_ended；四策略 + 100/50/25/0% 预算；购买不足/预算内选品；`ShopPurchase` / `AutoShopCompleted` 事件 |
| 周目切换 | SelectWorld 成功后 App 自动 resume 启动下一世界（旧版本需手动重开） |
| 回归 | cargo 101 passed（含 engine_shop_lineup 4）；tsc / vite 50 modules；Playwright 名单取消第三人 → participant_ids R01/R02，商店面板渲染、auto_shop 指令已提交；截图 docs/assets/v0.10-shop-lineup.png 与 v0.10-start-lineup.png |

### 血统 / 个人天赋 / 属性训练 / 确定性伤害（2026-12-28，D-026，v0.11.0）

| 项目 | 结果 |
|---|---|
| 商店扩容 | `data/shop.json` v2 共 23 件：6 装备、1 消耗品、6 血统（E–A）、6 个人天赋、4 属性训练；等级/价格/效果展示；新增 `buy_shop_item` 主神指定采购；`auto_shop` 识别新种类 |
| 血统与天赋 | 血统单槽（切换按差值修正 max HP）、个人天赋 2 槽；血统/天赋/训练/装备跨周目保留；`personal_talents` 进 schema 与投影 |
| 属性派生 | `攻击 = 2 + 体魄 + 强袭 + 装备/血统/天赋伤害`；`防御 = 1 + floor(体魄/2) + 护甲`；先攻仍 `2×体魄+观察`；血统/天赋 check bonus 进入其他修正（旧 cap） |
| 伤害 | 3D6 只决定命中；命中后 `max(1, 攻击−防御)`，无伤害骰、无暴击/闪避；敌人存活固定反扑 `max(1, enemy.attack−角色防御)`；击杀当次不反击；payload 带算式、rolls=[] |
| 敌人 | `data/combat.json` 两个可选敌人：W01 S03 锈蚀巡检机、W02 S12 隔离区游荡者；两个场景各加 `strike` 动作，不影响原通关路线；`enemy_hp` 入快照、新周目清空 |
| UI | TextLive 威胁条（名称/HP/攻防）+ 战斗字幕算式；GrowthPanel 新种类商品卡与「主神指定采购」；RosterPanel 显示血统、个人天赋、攻击/防御/先攻/检定加成 |
| 验证 | cargo **105 passed**（engine_combat_v011 4 项：公式/反击无骰、血统+天赋+训练+护甲应用、check bonus、真实回合 strike 3D6 命中）；tsc / vite 50 modules；Playwright 威胁条、字幕、23 商品、buy_shop_item 提交；截图 docs/assets/v0.11-combat.png、v0.11-shop-traits.png |
| 边界 | 先攻不另掷骰；无状态异常/暴击/闪避；敌人为可选遭遇，不新增世界/目标/成就；world_data_version 1.5.0 / R02 card_version 1.1.0，v0.10 旧存档需新开；安装包未重打 |

### 新存档全流程实测（2026-12-28，`tools/playthrough/src/bin/flow_v011.rs`）

`cargo run --offline -q --manifest-path tools/playthrough/Cargo.toml --bin flow_v011` → `FLOW OK`（seed 5，临时存档 `mgs_flow_v011_fresh`）：

- W01 只选 R01/R02：第 4 回合 clear，S 级；R01/R02 各 100 点，R03=0（未出战）。
- 主神指定采购：R01 观察训练 45（观察→5）、勘测镜 30、强心针 25（max HP→12）；R02 余烬之血 60（max HP→14、攻击→12）、加厚护腕 40。共 5 次 ShopPurchase，两人点数→0。
- 升级到空间 2 级；选 W02 并改为三人出战（属性的 5、血统保留）；resume 跑通 W02（第 7 回合 clear），三人各 100 点。
- AutoShop(profile, 100%)：5 件花 260，余额 40；R01 得「猎手瞳」、R02 得「铁骨」；R02 血统未覆盖。
- 再选 W01（R01/R03）：属性 5 与血统保留，lineup 生效，worlds_cleared=2，last_error=None。
- 该默认脚本不会主动选 strike；真实回合内 strike 已由 engine_combat_v011 第 4 项覆盖（W01 第 4 回合改 R02 为 strike，命中伤害 8、反击 1、HP 11、世界仍通关）。

### 取消 12 回合上限（2026-12-28，D-027，v0.12.0）

| 项目 | 结果 |
|---|---|
| 无限回合 | `decide_world_end` 不再追加 `round_limit_reached`；只由目标达成/失败、全员倒下、玩家中止结束。W01 第 13 回合取到对讲机仍会 `world_cleared`；round=99 无目标达成不会结束 |
| 调用预算 | 去掉 `角色数 × max_rounds × 5` 的整局请求次数上限；保留每阶段时限、单次超时、结构重试、token 顶与干预次数。`max_rounds` 仅作旧字段保留，不再参与判定/预算 |
| UI | App/LiveStream/PixelStage/RosterPanel/TacticalBoard/TextLive 六处只显示「第 N 回合」，不再显示 `/12` |
| 兼容 | 不改 `data/worlds` 文件（数据锁不变），刚才实机生成的 v0.11 存档可继续读取；旧存档内已经锁存的 `round_limit_reached` 仍可恢复显示 |
| 测试 | 新增 `engine_unlimited` 2 项；旧测试依赖旧 12 回合窗口的用例改为测试自带 `AbortAtBoundary`（不改产品规则）；`cargo test --workspace --offline` **107 passed** |
| 剧本方向 | 场景数无硬限制；原装或改编跑团剧本可多地点展开。下一步 AI-KP 受约束 beat 方案见 D-027（待实现） |

### 受约束 AI-KP（2026-12-28，D-028，v0.13.0）

| 项目 | 结果 |
|---|---|
| 引入 | `data/keeper.json` worlds→beats（当前空骨架，不改变 W01/W02）；beat 自带 trigger/instruction/fallback_narration |
| 候选门槛 | 每回合广播前，只有触发条件全真且未播出的 beat 进入 `KeeperContext`；支持 round_gte/round_eq/objective/clue/item/fact/enemy_defeated/keeper_beat/all_alive |
| 权限边界 | KP 只能选候选 beat_id + narration；无 HP/物品/事实/场景/检定接口；引擎记录 keeper_fired 并写 KeeperBeatPlayed，再 refresh_objectives/lock_world_end |
| 非法兜底 | 非法 beat_id / 空决定 / 来源错误 → KeeperBeatRejected(main_god_only) → 第一条候选的 fallback_narration 继续（source=script_fallback）|
| 来源 | DecisionSource::decide_keeper 默认 None；FixtureDecisionSource::insert_keeper(round, choice)；AiDecisionSource 读 data/prompts/keeper_v1.md，经 AiGateway.call 解析 {beat_id,narration}，token 进 state |
| 存储/UI | progress.keeper_fired（新周目清空）；事件 schema+ALLOWED 41 类型；narrative 显示 KeeperBeatPlayed.narration；LiveStream 标签 |
| 验证 | engine_keeper 2 项通过（候选/keeper_beat 解锁/无效拒绝兜底；临时 data 的 W01 第 1 回合真实 KP 调用 source=ai 且每 beat 仅一次）；cargo 109 passed；tsc/vite 50 modules |
| 边界 | 本轮只完成 KP 引擎/契约/prompt/回归；具体剧本 beats 尚未填入 keeper.json（下一步接《无光的灯塔》）|

### v0.13.1 旁白对角色 AI 可见（2026-12-28，D-028）

- 修复前：`AiDecisionSource::build_request` 的公开上下文只抽 `CommunicationSent`，玩家 AI 看不到 `KeeperBeatPlayed`；人看的 TextLive 能看到。
- 修复后：`visibility=public` 的 KP 旁白转成 `speaker=KP` 的 `PublicMessage`，进入每个角色 AI 的公开上下文（与公开通讯共用最近 2 回合/每条 200 字裁剪）；`KeeperBeatRejected(main_god_only)` 不进入。
- 单测 `keeper_narration_reaches_role_ai_as_public_message_but_rejection_does_not` 通过；全套 **110 passed**。

### v0.14.0 剧本文件夹自动读取 + 主动存档（2026-12-28，D-029/D-030）

- 剧本：`data/worlds/` 所有 `*.json` 启动扫描（README 等非 JSON 忽略）；起始世界下拉从 `scenario_preview` 动态生成。测试：复制 data 后放 `ZZZ_new_story.json` → `load_data_dir` 得 W01/W02/W99，数据锁记录 `worlds/ZZZ_new_story.json`。
- 手动存档：`<save_dir>/manual/` 独立双槽；顶栏「手动存档」可运行中写；起始页/顶栏「读取手动存档」；自动槽复选框改为「读取自动存档（双槽）」。测试：手动存档后删自动槽，手动位仍在，restore 后快照/日志一致。运行中禁止读取（等本局结束）；读取不改手动位。
- 验证：cargo workspace **112 passed**；Tauri `cargo check` 通过；修复上版 Cargo.lock 误把 typed-path 0.13.0 替成 0.13.1 的依赖错误。

### v0.14.1 多 AI 实机试跑（2026-12-28，D-031）

- 三路真实 provider：R01 官方 deepseek-chat；R02 WorkBuddy deepseek-v4-pro（临时本机 SSE 适配）；KP 官方 deepseek-chat。用 `tools/playthrough` 的 live_multi 跑 W01 seed5，两角色 lineup `[R01,R02]`。
- 最终：**第 9 回合 world_cleared，S 级，R01/R02 各 100 个人点**；36 AIRequestDispatched（R01 18/R02 18）、36 logical_calls、18 ActionSubmitted、18 CommunicationSent、3 KeeperBeatPlayed、0 timeout、0 late；1 次跨门动态前置条件按规则拒绝。
- 修复（由真实模型暴露）：① 阶段专属输出示例（通讯字段不能 null，公开 target_id=null，行动阶段 communication=null）；② ActionSpec 带 description、visible_info 带世界/场景描述、公开目标及完成标记，hidden 目标仍隐藏；③ keeper `Ok(None)`=来源不启用 KP 不写拒；④ W01 keeper beats 3 条，由 KP 选并写旁白。
- 成功证据：`docs/evidence/live-multi-ai-2026-12-28/summary.json`、`events.jsonl`（55KB）。此前两次试跑分别暴露 prompt 矛盾和缺少目标/动作说明；失败日志不留。
- 注意：W01/W02 数据文件未改；没有新建 W03 跑团剧本。`keeper.json` 仅在来源返回 KP 选择时触发；普通 fixture source 返回 None 不触发。

### v0.15.0 剧本重制与一次性选择（D-032，部分完成）

- 正式 data 仅《无光的灯塔》《闹鬼屋》两个中文名4场景剧本；旧 W01/W02 已移入 `testdata/legacy_data` 作为断网回归 fixture。生产 schema 验证通过；两本默认 fixture 脚本都能 world_cleared。
- 一次性：`progress.scenarios_played` + `team_wipe_pending` 随存档；已选剧本拒绝重选；`all_dead` 后下一有效选择（有活人的新队）清空旧历史。`engine_named_scenarios` 3 项通过。
- 全套 cargo **115 passed**。未完成：AI 购后选本接入、GrowthPanel 仍人工选、TacticalBoard 新场景布局、鼠标实机重跑。
