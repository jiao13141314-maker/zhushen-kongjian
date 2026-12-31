// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! AI 网关统一入口：live / fixture 双 provider、有限纠错、失败分类、脱敏录制与统计。

use std::path::{Path, PathBuf};

use maingodspace_core::model::{ContextBudget, FixtureKeys};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fixture::{
    append_recording, canonical_json, request_summary, validate_fixture_keys,
    FixtureIdentity, FixtureLookupError, FixtureMatch, FixtureRecord, FixtureStore,
};
use crate::live::{CurlTransport, LiveRequest, Transport};
use crate::output::{validate_output, FailureCategory, OutputSpec, OutputValidationError, StructuredOutput};
use crate::prompt::CallType;
use crate::ProviderKind;

#[derive(Debug, Clone)]
pub struct GatewayConfig {
    pub provider: ProviderKind,
    pub strict: bool,
    pub recording_enabled: bool,
    pub recordings_dir: PathBuf,
    pub fixture_epoch: u32,
    pub system_prompt_version: String,
    pub model_name: String,
    pub model_parameters: Value,
    pub max_tokens: u32,
    pub timeout_seconds: u32,
    pub network_retries: u32,
    pub structure_retries_max: u32,
    pub api_key: String,
    pub base_url: String,
    pub fixture_keys: FixtureKeys,
    pub context_budget: ContextBudget,
}

impl GatewayConfig {
    /// 从 data/constants.json 提取键与预算配置（不内联数值）。
    pub fn from_constants(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("读取 {} 失败：{}", path.display(), e))?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| format!("解析 {} 失败：{}", path.display(), e))?;
        let fixture: FixtureKeys = serde_json::from_value(value.get("fixture").cloned()
            .ok_or_else(|| "constants.json 缺少 fixture 段".to_string())?)
            .map_err(|e| format!("fixture 段解析失败：{}", e))?;
        let ai_budget: maingodspace_core::model::AiBudget = serde_json::from_value(
            value.get("ai_budget").cloned().ok_or_else(|| "constants.json 缺少 ai_budget 段".to_string())?
        ).map_err(|e| format!("ai_budget 段解析失败：{}", e))?;
        let context_budget: ContextBudget = serde_json::from_value(
            value.get("context").cloned().ok_or_else(|| "constants.json 缺少 context 段".to_string())?
        ).map_err(|e| format!("context 段解析失败：{}", e))?;
        let errs = validate_fixture_keys(&fixture);
        if !errs.is_empty() {
            return Err(errs.join("；"));
        }
        Ok(Self {
            provider: ProviderKind::Fixture,
            strict: false,
            recording_enabled: false,
            recordings_dir: PathBuf::from("recordings"),
            fixture_epoch: fixture.epoch,
            system_prompt_version: crate::prompt::DEFAULT_SYSTEM_PROMPT_VERSION.into(),
            model_name: "fixture-model".into(),
            model_parameters: serde_json::json!({}),
            max_tokens: ai_budget.max_tokens,
            timeout_seconds: ai_budget.request_timeout_seconds,
            network_retries: ai_budget.network_retries,
            structure_retries_max: ai_budget.structure_retries_max,
            api_key: std::env::var("MGS_AI_API_KEY").unwrap_or_default(),
            base_url: "https://api.example.com/v1".into(),
            fixture_keys: fixture,
            context_budget,
        })
    }
}

/// 调用身份种子：由 Engine 与提示词组装结果提供，所有版本字段显式传入。
#[derive(Debug, Clone)]
pub struct IdentitySeed {
    pub role_id: String,
    pub world_id: String,
    pub round: u32,
    pub call_type: CallType,
    pub call_seq: u32,
    pub character_card_version: String,
    pub prompt_hash: String,
    pub world_data_version: String,
    pub rules_version: String,
}

#[derive(Debug, Clone)]
pub struct AiRequest {
    pub seed: IdentitySeed,
    pub system_prompt: String,
    pub user_prompt: String,
    pub visibility: String,
    pub timeout_seconds: u32,
    pub request_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallFailure {
    pub category: FailureCategory,
    pub code: String,
    pub message: String,
    pub raw_output: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CallOutcome {
    pub request_id: String,
    pub response_text: String,
    pub truncated: bool,
    pub failure: Option<CallFailure>,
    pub fixture_id: Option<String>,
    pub stale_fields: Vec<String>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub recorded_path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StaleWarning {
    pub fixture_id: String,
    pub stale_fields: Vec<String>,
    pub role_id: String,
    pub round: u32,
    pub call_type: String,
    pub call_seq: u32,
}

pub struct AiGateway {
    pub config: GatewayConfig,
    pub store: FixtureStore,
    transport: Box<dyn Transport>,
    pub total_input_tokens: u64,
    pub total_output_tokens: u64,
    pub total_request_attempts: u32,
    pub stale_warnings: Vec<StaleWarning>,
}

impl AiGateway {
    pub fn new(config: GatewayConfig, transport: Box<dyn Transport>) -> Result<Self, String> {
        let errs = validate_fixture_keys(&config.fixture_keys);
        if !errs.is_empty() {
            return Err(errs.join("；"));
        }
        // 实时角色之间不共享录制，也无需为每个角色反复读取整份历史。
        let store = if config.provider == ProviderKind::Fixture {
            FixtureStore::load(&config.recordings_dir)?
        } else {
            FixtureStore { dir: config.recordings_dir.clone(), ..Default::default() }
        };
        Ok(Self {
            config,
            store,
            transport,
            total_input_tokens: 0,
            total_output_tokens: 0,
            total_request_attempts: 0,
            stale_warnings: Vec::new(),
        })
    }

    pub fn with_default_transport(config: GatewayConfig) -> Result<Self, String> {
        Self::new(config, Box::new(CurlTransport))
    }

    pub fn reload_store(&mut self) -> Result<(), String> {
        self.store = FixtureStore::load(&self.config.recordings_dir)?;
        Ok(())
    }

    pub fn identity(&self, seed: &IdentitySeed) -> FixtureIdentity {
        FixtureIdentity {
            role_id: seed.role_id.clone(),
            world_id: seed.world_id.clone(),
            round: seed.round,
            call_type: seed.call_type,
            call_seq: seed.call_seq,
            fixture_epoch: self.config.fixture_epoch,
            character_card_version: seed.character_card_version.clone(),
            prompt_hash: seed.prompt_hash.clone(),
            world_data_version: seed.world_data_version.clone(),
            rules_version: seed.rules_version.clone(),
            system_prompt_version: self.config.system_prompt_version.clone(),
            model_name: self.config.model_name.clone(),
            model_parameters: canonical_json(&self.config.model_parameters),
        }
    }

    /// 单次请求；无论 live 还是 fixture，每次调用都计入 request_attempts。
    pub fn call(&mut self, req: &AiRequest) -> CallOutcome {
        self.total_request_attempts = self.total_request_attempts.saturating_add(1);
        let identity = self.identity(&req.seed);
        let outcome = match self.config.provider {
            ProviderKind::Fixture => self.call_fixture(req, &identity),
            ProviderKind::Live => self.call_live(req, &identity),
        };
        self.total_input_tokens = self.total_input_tokens.saturating_add(outcome.input_tokens);
        self.total_output_tokens = self.total_output_tokens.saturating_add(outcome.output_tokens);
        outcome
    }

    fn call_fixture(&mut self, req: &AiRequest, identity: &FixtureIdentity) -> CallOutcome {
        let base = CallOutcome {
            request_id: req.request_id.clone(),
            response_text: String::new(),
            truncated: false,
            failure: None,
            fixture_id: None,
            stale_fields: Vec::new(),
            input_tokens: 0,
            output_tokens: 0,
            recorded_path: None,
        };
        // 新录制回放真实用量和截断标记，旧录制继续使用确定性估算。
        let replay = |record: FixtureRecord, stale_fields| {
            let summary = &record.request_summary;
            CallOutcome {
                input_tokens: summary["input_tokens"].as_u64().unwrap_or_else(|| {
                    u64::from(crate::context::estimate_tokens(&req.system_prompt))
                        + u64::from(crate::context::estimate_tokens(&req.user_prompt))
                }),
                output_tokens: summary["output_tokens"].as_u64()
                    .unwrap_or_else(|| u64::from(crate::context::estimate_tokens(&record.response_text))),
                truncated: summary["truncated"].as_bool().unwrap_or(false),
                response_text: record.response_text,
                fixture_id: Some(record.id),
                stale_fields,
                ..base.clone()
            }
        };
        match self.store.lookup(identity, &self.config.fixture_keys) {
            Err(FixtureLookupError::Miss { detail }) => CallOutcome {
                failure: Some(CallFailure {
                    category: FailureCategory::FixtureMiss,
                    code: "fixture_miss".into(),
                    message: format!("fixture 未命中，绝不回退 live API：{}", detail),
                    raw_output: None,
                }),
                ..base
            },
            Err(FixtureLookupError::Duplicate { ids }) => CallOutcome {
                failure: Some(CallFailure {
                    category: FailureCategory::FixtureMiss,
                    code: "fixture_duplicate".into(),
                    message: format!("hard key 重复命中多个 fixture：{}", ids.join(", ")),
                    raw_output: None,
                }),
                ..base
            },
            Ok(FixtureMatch::Stale { record, stale_fields }) => {
                self.stale_warnings.push(StaleWarning {
                    fixture_id: record.id.clone(),
                    stale_fields: stale_fields.clone(),
                    role_id: identity.role_id.clone(),
                    round: identity.round,
                    call_type: identity.call_type.as_str().into(),
                    call_seq: identity.call_seq,
                });
                if self.config.strict {
                    CallOutcome {
                        failure: Some(CallFailure {
                            category: FailureCategory::FixtureStale,
                            code: "fixture_stale".into(),
                            message: format!("--strict 模式下 stale 判红：{}", stale_fields.join(", ")),
                            raw_output: None,
                        }),
                        fixture_id: Some(record.id),
                        stale_fields,
                        ..base
                    }
                } else {
                    replay(record, stale_fields)
                }
            }
            Ok(FixtureMatch::Hit(record)) => replay(record, Vec::new()),
        }
    }

    fn call_live(&mut self, req: &AiRequest, identity: &FixtureIdentity) -> CallOutcome {
        let live_req = LiveRequest {
            system_prompt: req.system_prompt.clone(),
            user_prompt: req.user_prompt.clone(),
            model: self.config.model_name.clone(),
            max_tokens: self.config.max_tokens,
            timeout_seconds: req.timeout_seconds.min(self.config.timeout_seconds).max(1),
            api_key: self.config.api_key.clone(),
            base_url: self.config.base_url.clone(),
            model_parameters: self.config.model_parameters.clone(),
            request_id: req.request_id.clone(),
        };
        // 这里恰好发送一次。引擎按角色预占重试配额，不能在传输层再隐式倍增请求。
        let resp = match self.transport.send(&live_req) {
            Ok(response) => response,
            Err(err) => return CallOutcome {
                request_id: req.request_id.clone(),
                response_text: String::new(),
                truncated: false,
                failure: Some(CallFailure {
                    category: err.category,
                    code: err.category.as_str().into(),
                    message: crate::fixture::redact_text(&err.message),
                    raw_output: None,
                }),
                fixture_id: None,
                stale_fields: Vec::new(),
                input_tokens: 0,
                output_tokens: 0,
                recorded_path: None,
            },
        };
        let mut out = CallOutcome {
            request_id: req.request_id.clone(),
            response_text: resp.text,
            truncated: resp.truncated,
            failure: None,
            fixture_id: None,
            stale_fields: Vec::new(),
            input_tokens: resp.input_tokens,
            output_tokens: resp.output_tokens,
            recorded_path: None,
        };
        if self.config.recording_enabled {
            // 发起私聊前请求仍是公开的，不能仅凭请求可见性公开这次回复。
            let public = req.visibility == "public" && !out.truncated
                && crate::fixture::response_is_public(identity.call_type, &out.response_text);
            let mut summary = request_summary(identity, self.config.max_tokens);
            summary["input_tokens"] = out.input_tokens.into();
            summary["output_tokens"] = out.output_tokens.into();
            summary["truncated"] = out.truncated.into();
            let record = FixtureRecord {
                id: req.request_id.clone(),
                identity: identity.clone(),
                visibility: if public { "public" } else { "private" }.into(),
                request_summary: summary,
                response_text: out.response_text.clone(),
                created_at: "deterministic".into(),
            };
            out.recorded_path = append_recording(&self.config.recordings_dir, &record).ok();
        }
        out
    }
    /// 6.3 有限纠错：最多 structure_retries_max 次纠正/重试尝试，均计入 request_attempts。
    /// 每次纠正递增 call_seq（不修改 prompt 文本，以保持 prompt_hash 与 fixture 身份稳定）。
    pub fn call_with_validation(
        &mut self,
        req: &AiRequest,
        spec: &OutputSpec,
    ) -> Result<StructuredOutput, CallFailure> {
        let max_attempts = self.config.structure_retries_max.saturating_add(1);
        let mut retries_left = self.config.network_retries;
        let mut last_failure: Option<CallFailure> = None;
        for attempt in 0..max_attempts {
            let mut current = req.clone();
            current.seed.call_seq = req.seed.call_seq.saturating_add(attempt);
            current.request_id = format!("{}-try{}", req.request_id, attempt);
            let outcome = self.call(&current);
            if let Some(f) = outcome.failure {
                if retries_left > 0 && attempt + 1 < max_attempts
                    && f.category == FailureCategory::NetworkError
                {
                    retries_left -= 1;
                    continue;
                }
                return Err(f);
            }
            match validate_output(&outcome.response_text, spec, outcome.truncated) {
                Ok(parsed) => return Ok(parsed),
                Err(OutputValidationError { category, code, message }) => {
                    last_failure = Some(CallFailure {
                        category,
                        code,
                        message,
                        raw_output: Some(outcome.response_text),
                    });
                    if category == FailureCategory::ModelRefusal {
                        break;
                    }
                }
            }
        }
        Err(last_failure.unwrap_or(CallFailure {
            category: FailureCategory::StructuredOutputError,
            code: "no_attempts".into(),
            message: "没有可用纠错额度".into(),
            raw_output: None,
        }))
    }

    /// 汇总过期清单（按 fixture id 去重并列出变化字段）。
    pub fn stale_summary(&self) -> Vec<StaleWarning> {
        let mut seen = std::collections::BTreeMap::new();
        for w in &self.stale_warnings {
            seen.entry(w.fixture_id.clone()).or_insert_with(|| w.clone());
        }
        seen.into_values().collect()
    }
}
