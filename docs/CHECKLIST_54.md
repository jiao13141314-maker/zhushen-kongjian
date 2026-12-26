# 最终验收标准清单（54 条，原文照录）

> 来源：`主神空间_v1.4_最终开发规格.txt` 第 16 章；本文件保证仓库自包含，不依赖外部附件。
> 状态回填见 `docs/ACCEPTANCE.md`，未运行不得标「已通过」。

必须逐项验收。每条后面注明测法；标「手测」的需要人工过一遍，其余必须由自动化测试覆盖。

1. 双击 EXE 可进入独立桌面大厅，不需要浏览器。 → 手测
2. Engine 可以脱离 UI 在终端独立运行。 → scripts/run-engine.ps1 --provider fixture
3. Core 关键规则单元测试通过。 → test-core.ps1（check_3d6 / conflict_order / price_table）
4. 3 名 AI 轮回者可自动运行一个世界并结算。 → test-engine（fixture 跑完整一局）
5. 世界和场景由 JSON 定义，AI 无法自行生成新关卡。 → test-engine（注入自造场景，应被拒）
6. AI 只能从场景动作集中提交行动。 → test-engine action_not_in_set
7. AI 无法自行宣布检定成功、伤害、物品获得或死亡结果。 → test-engine narration_rejected
8. 私聊正文只对双方和主神复盘可见。 → test-engine private_secret_92831
9. 空投正确扣除神力和干预次数，并留下世界痕迹。 → test-engine air_drop
10. 奖励有二次确认并显示价格。 → 手测 + test-engine reward_requires_confirm
11. 免死成功后生命为 1，扣除 100 神力，其他角色只能观察到异常现象。 → test-engine death_override
12. 免死拒绝后角色正常死亡并进入记忆体流程。 → test-engine death_override_decline
13. AI API 报错不会影响其他角色继续运行。 → test-build（provider 返回 500）
14. 非法结构化输出经过有限重试后被安全拒绝。 → test-ai bad_json_twice
15. 存档在程序关闭后仍然存在，并能继续读取。 → 手测 + test-engine save_roundtrip
16. 记忆体继承能真实改变新角色的属性或技能。 → test-engine inheritance_changes_stats（v1.4：归 P8，延后到 v1.4 里程碑，不计入 V0.3 门槛）
17. UI 关闭或重做不需要重写 Core。 → 手测（删 apps/desktop 后 test-core 仍全绿）
18. 所有价格均来自外置 constants.json。 → test-core no_hardcoded_price（改价后结果跟着变）
19. Core 和价格表可在断网状态下测试。 → 断网跑 test-core.ps1
20. 日志能还原每次行动的意图、校验、骰点、结果和状态变化。 → test-engine log_replay

v1.1 新增：

21. 属性 / 技能 / 装备修正严格按 5.2 的映射表计算，属性 1～5 边界与总修正封顶（+6/-3）正确。 → test-core attr_modifier_table
22. 同回合冲突（两人同时开同一扇门）按 priority → initiative → id 裁决且可复现。 → test-core conflict_order
23. 每个场景都有 wait / observe；连续 2 次非法动作落 wait，不记为失联。 → test-engine fallback_action
24. 同一回合 3 个角色调用并发发出（日志时间戳差 \< 2 秒），整回合等待不超过 90 秒。 → test-engine parallel_calls
25. 一局多次干预后，金库余额 / 本局可用 / 本局已花 三个数互相自洽。 → test-engine treasury_math
26. 一回合两人同时死亡：弹窗逐个出现；60 秒无应答按不干预处理并写 InterventionTimedOut。 → test-engine death_queue_timeout

v1.2 新增专项验收：

27. Tauri/Rust 首选栈或 Electron/TypeScript 备用栈必须完整配对；Engine 由桌面端直接调用，不启动第二个进程或 localhost 服务。 → 手测 + 架构检查
28. 本回合通讯投递完成后，角色才收到本回合通讯上下文并提交行动；fixture 能验证阶段顺序。 → test-engine communication_before_action
29. 私聊回应最多一次，最多形成发起方 + 接收方两条消息；不产生第三条追问。 → test-engine private_reply_limit
30. 每角色每回合调用预算覆盖 communication / private_reply / action 三类调用，未触发回应时不虚增实际请求数。 → test-engine call_budget_by_type
31. 整回合从 AI 调用启动至绝对截止不超过 90 秒；截止时取消未完成请求，已完成提交不重复。 → test-engine round_deadline_cancel
32. fixture 必须校验 prompt_hash、角色卡/世界/rules/system prompt 版本、模型名与参数；任一不匹配或未命中均报错且不调用 live API。 → test-ai fixture_identity_mismatch
33. 同一 fixture、存档、随机种子和版本快照重复运行，世界状态与事件日志哈希一致。 → test-engine replay_determinism
34. 神力账本示例 1000 → 获得 200 → 消费 100，最终金库 1100、本局可用 800、本局已花 100；结束不重复返还。 → test-engine treasury_math_v12
35. absolute 底线由 Engine 强校验；strong / soft 底线仍保留 AI 权衡空间；exception 按配置生效并留痕。 → test-engine boundary_enforcement
36. 同回合争夺唯一目标时先行动者改变状态后，后续行动在结算时重验前置条件并产生确定结果。 → test-engine dynamic_precondition_recheck
37. V0.1 不允许结算阶段临时反制；防御行动必须预先提交或来自被动效果。 → test-engine no_late_reaction
38. 免死倒计时从弹窗进入可交互状态开始；暂停、退出重开与异常恢复均符合剩余时间规则。 → test-engine intervention_timer_resume
39. 旧世界存档使用开局锁定的数据版本；修改 data JSON 不得静默改变旧世界。 → test-engine world_data_version_lock
40. 事件日志包含 event_id、round_id、source、correlation_id；可从行动追踪到检定、伤害与状态变化。 → test-engine event_correlation
41. 双槽存档每次写入后校验新槽；损坏时可明确识别并恢复上一有效槽，不静默重置。 → test-engine save_slot_recovery

v1.3 新增专项验收：

42. 三阶段各有独立时限，到点立刻收尾进入下一阶段；单次超时按阶段剩余时间截断，重试不跨阶段。 → test-engine stage_deadline
43. 骰值按 (seed, round, action_order, character_id, check_id) 哈希派生；颠倒并发完成顺序，结果不变；同 seed 跑 100 次哈希一致。 → test-core dice_derivation
44. 单局预算按 calls_per_role_per_round=5 计算；logical_calls 与 request_attempts 分开计数，纠错次数不挤占合法提交。 → test-engine call_budget_split
45. phase 只接受 3.4 的 8 个枚举值，转移合法；存档里出现其它值拒绝加载。 → test-engine phase_enum_transitions
46. 改写事实只能命中 mutable:true 的字段；改 objectives / 他人 HP / 未发现的事实一律拒绝并写事件。 → test-engine fact_mutation_whitelist
47. 上下文超限按 6.1 顺序裁剪：角色卡、当前动作集、本回合可见信息永不被裁；输入 ≤ 3000 tokens。 → test-ai context_trim_budget
48. 同一角色收到多条私聊时只回应 1 条并标明回给谁；其余记已读未回应，不产生第二条回应。 → test-engine multi_private_reply_choice
49. 免死计入 3 次总干预额度；第 3 次用完后干预入口置灰，不出现第 4 次。 → test-engine intervention_quota_shared
50. 复盘面板只读、开合不改变回合状态；「含私聊」视图不进任何角色上下文。 → 手测 + test-engine review_readonly

v1.4 新增专项验收：

51. 两人同回合濒死，首个弹窗选干预后强杀进程重启：剩余弹窗续弹、结算从 resolve_cursor 继续，HP／神力／干预次数不重复变化；重复提交同一 decision_id 只生效一次。 → test-engine resume_idempotent
52. 3 路并发请求下 request_attempts 不超上限（预占生效）；截止后才到的响应被丢弃并写 AIRequestLate，不改状态、不计入成功提交。 → test-engine attempt_reservation_late_drop
53. input_tokens_per_run / output_tokens_per_run 触顶后不再发新请求并按安全结算收尾；值为 null 时正常运行不误触发。 → test-engine token_cap_degrade
54. 末回合同时满足通关与全员死亡、以及玩家中止与目标达成两组组合：结束原因分别为 all_dead 与 player_aborted；弹窗未答完不提前判全灭；WorldEnded 只写一次且 dropped_reasons 含另一原因。 → test-engine world_end_priority
