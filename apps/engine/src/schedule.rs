// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.6 阶段内并发调度、时钟抽象与迟到响应记录（验收 24 / 31 / 52）。
//! 默认使用 VirtualClock 保证回放确定性；桌面端与并发验收可注入 WallClock 真实并发计时。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::command::{DecisionSource, RoleContext, ScriptPayload};

/// 单调毫秒时钟；不消费系统随机源。
pub trait RequestClock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// 确定性虚拟时钟：默认 0，测试可精确推进以模拟阶段超时与迟到响应。
#[derive(Debug, Default)]
pub struct VirtualClock {
    now_ms: AtomicU64,
}

impl VirtualClock {
    pub fn new() -> Self {
        Self { now_ms: AtomicU64::new(0) }
    }

    pub fn set_ms(&self, ms: u64) {
        self.now_ms.store(ms, Ordering::SeqCst);
    }

    pub fn advance_ms(&self, delta: u64) {
        self.now_ms.fetch_add(delta, Ordering::SeqCst);
    }
}

impl RequestClock for VirtualClock {
    fn now_ms(&self) -> u64 {
        self.now_ms.load(Ordering::SeqCst)
    }
}

/// 真实墙钟毫秒（用于验收 24 的并发时间戳差 < 2 秒）。
#[derive(Debug, Default, Clone, Copy)]
pub struct WallClock;

impl RequestClock for WallClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

/// 一次模型请求的结果与可观测时间/token 计量。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatchResult {
    pub role_id: String,
    pub call_seq: u32,
    pub request_id: String,
    pub outcome: Result<ScriptPayload, String>,
    pub dispatched_at_ms: u64,
    pub arrived_at_ms: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// 单次请求超时（区别于阶段/整回合截止的取消）。
    pub timed_out: bool,
}

impl DispatchResult {
    pub fn elapsed_ms(&self) -> u64 {
        self.arrived_at_ms.saturating_sub(self.dispatched_at_ms)
    }
}

/// 阶段内批量发出记录（供验收 24 核查时间戳差）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageDispatchRecord {
    pub round: u32,
    pub stage: String,
    pub request_ids: Vec<String>,
    pub dispatched_at_ms: Vec<u64>,
    pub dispatch_span_ms: u64,
}

impl StageDispatchRecord {
    pub fn new(round: u32, stage: &str, results: &[DispatchResult]) -> Self {
        let request_ids = results.iter().map(|r| r.request_id.clone()).collect();
        let dispatched_at_ms: Vec<u64> = results.iter().map(|r| r.dispatched_at_ms).collect();
        let min = dispatched_at_ms.iter().copied().min().unwrap_or(0);
        let max = dispatched_at_ms.iter().copied().max().unwrap_or(0);
        Self {
            round,
            stage: stage.into(),
            request_ids,
            dispatched_at_ms,
            dispatch_span_ms: max.saturating_sub(min),
        }
    }
}

/// 截止后被丢弃迟到响应记录（验收 52）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LateDropRecord {
    pub round: u32,
    pub stage: String,
    pub request_id: String,
    pub role_id: String,
    pub over_by_seconds: u32,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// 用 std::thread::scope 在同一阶段真正并发发出多个角色请求的决策源。
/// 单个角色失败只影响该角色，不阻塞其他线程或 Engine（验收 13 / 24）。
pub struct ParallelDecisionSource<F> {
    pub worker: F,
    pub clock: Arc<dyn RequestClock>,
}

impl<F> ParallelDecisionSource<F>
where
    F: Fn(&RoleContext<'_>) -> Result<ScriptPayload, String> + Send + Sync,
{
    pub fn new(clock: Arc<dyn RequestClock>, worker: F) -> Self {
        Self { worker, clock }
    }
}

impl<F> DecisionSource for ParallelDecisionSource<F>
where
    F: Fn(&RoleContext<'_>) -> Result<ScriptPayload, String> + Send + Sync,
{
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        (self.worker)(ctx)
    }

    fn decide_batch(
        &mut self,
        contexts: &[RoleContext<'_>],
        clock: &dyn RequestClock,
    ) -> Vec<DispatchResult> {
        let worker = &self.worker;
        std::thread::scope(|scope| {
            let handles: Vec<_> = contexts
                .iter()
                .map(|ctx| {
                    scope.spawn(move || {
                        let dispatched_at_ms = clock.now_ms();
                        let outcome = worker(ctx);
                        let arrived_at_ms = clock.now_ms();
                        (ctx, outcome, dispatched_at_ms, arrived_at_ms)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| {
                    let (ctx, outcome, dispatched_at_ms, arrived_at_ms) =
                        handle.join().expect("并发决策线程异常退出");
                    DispatchResult {
                        role_id: ctx.character_id.to_string(),
                        call_seq: ctx.call_seq,
                        request_id: format!(
                            "req-r{}-{}-{}-s{}",
                            ctx.state.round,
                            ctx.call_type.as_str(),
                            ctx.character_id,
                            ctx.call_seq
                        ),
                        outcome,
                        dispatched_at_ms,
                        arrived_at_ms,
                        input_tokens: 0,
                        output_tokens: 0,
                        timed_out: false,
                    }
                })
                .collect()
        })
    }
}
