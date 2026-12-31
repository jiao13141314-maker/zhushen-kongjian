// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! AI 网关（规格第 6 章）：live / fixture 双 provider、五段提示词、上下文裁剪、
//! 结构化输出校验与有限纠错、hard/soft fixture 分层匹配与脱敏录制。

pub mod context;
pub mod fixture;
pub mod gateway;
pub mod live;
pub mod output;
pub mod prompt;
pub mod sol;

pub use context::{
    estimate_tokens, trim_context, ContextEvent, ContextInput, MemoryItem, PrivateMessage,
    PublicMessage, TrimmedContext,
};
pub use fixture::{
    validate_fixture_keys, FixtureIdentity, FixtureLookupError, FixtureMatch, FixtureRecord,
    FixtureStore, EXPECTED_HARD_KEY, EXPECTED_SOFT_KEY,
};
pub use gateway::{
    AiGateway, AiRequest, CallFailure, CallOutcome, GatewayConfig, IdentitySeed, StaleWarning,
};
pub use live::{CurlTransport, LiveRequest, LiveResponse, Transport, TransportError};
pub use output::{
    classify_refusal, validate_output, ActionOutput, CommunicationChannel, CommunicationOutput,
    FailureCategory, OutputSpec, OutputValidationError, StructuredOutput,
};
pub use prompt::{
    build_prompt, compute_prompt_hash, load_system_prompt, protected_tokens, ActionSpec, CallType,
    PromptBundle, PromptSection, PromptSpec, SectionKind, DEFAULT_SYSTEM_PROMPT_VERSION,
    SYSTEM_PROMPT_FILE,
};

pub use maingodspace_core as core;

/// AI 网关 provider 类型（规格 6.5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    Live,
    Fixture,
}
