// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.2 / 6.3 结构化输出与校验（纯函数）。
//! 不要求模型输出隐藏思维链；只校验可供游戏使用的简短理由与意图。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::prompt::CallType;

/// 6.4 / 6.6 失败分类（日志分别记录，密钥不入录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureCategory {
    AuthFailure,
    RateLimited,
    NetworkError,
    RequestTimeout,
    RoundDeadline,
    StructuredOutputError,
    FixtureMiss,
    FixtureStale,
    ModelRefusal,
    BudgetExhausted,
}

impl FailureCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            FailureCategory::AuthFailure => "auth_failure",
            FailureCategory::RateLimited => "rate_limited",
            FailureCategory::NetworkError => "network_error",
            FailureCategory::RequestTimeout => "request_timeout",
            FailureCategory::RoundDeadline => "round_deadline",
            FailureCategory::StructuredOutputError => "structured_output_error",
            FailureCategory::FixtureMiss => "fixture_miss",
            FailureCategory::FixtureStale => "fixture_stale",
            FailureCategory::ModelRefusal => "model_refusal",
            FailureCategory::BudgetExhausted => "budget_exhausted",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputValidationError {
    pub category: FailureCategory,
    pub code: String,
    pub message: String,
}

impl OutputValidationError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            category: FailureCategory::StructuredOutputError,
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommunicationChannel {
    Public,
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunicationOutput {
    pub channel: CommunicationChannel,
    pub target_id: Option<String>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionOutput {
    pub action_id: String,
    pub target_id: Option<String>,
    #[serde(default)]
    pub params: BTreeMap<String, Value>,
    pub intent: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuredOutput {
    #[serde(default)]
    pub internal_reasoning_summary: Option<String>,
    #[serde(default)]
    pub communication: Option<CommunicationOutput>,
    #[serde(default)]
    pub action: Option<ActionOutput>,
    #[serde(default)]
    pub emotion_or_attitude: Option<String>,
    #[serde(default)]
    pub confidence_or_uncertainty: Option<String>,
}

/// 输出校验所依赖的程序侧事实（全部来自 Engine，不由 AI 自报）。
#[derive(Debug, Clone)]
pub struct OutputSpec {
    pub call_type: CallType,
    pub role_id: String,
    pub alive: bool,
    pub can_act: bool,
    pub legal_action_ids: Vec<String>,
    /// 每个动作允许的目标 ID 列表；空键表示无目标约束。
    pub legal_targets: BTreeMap<String, Vec<String>>,
    pub known_roles: Vec<String>,
}

fn is_null_or_absent(value: Option<&Value>) -> bool {
    value.is_none() || value.is_some_and(|v| v.is_null())
}

/// 检测模型拒绝（6.4 分类：model_refusal）。
pub fn classify_refusal(raw: &str) -> Option<OutputValidationError> {
    let lower = raw.to_lowercase();
    let refusal = lower.contains("i cannot ")
        || lower.contains("i can't ")
        || lower.contains("as an ai")
        || lower.contains("\"refusal\"")
        || raw.contains("抱歉，我无法")
        || raw.contains("我不能协助");
    if refusal {
        Some(OutputValidationError {
            category: FailureCategory::ModelRefusal,
            code: "model_refusal".into(),
            message: "模型拒绝输出决策".into(),
        })
    } else {
        None
    }
}

/// 校验原始响应；`truncated` 由传输层依据 finish_reason 或字节长度给出。
pub fn validate_output(
    raw: &str,
    spec: &OutputSpec,
    truncated: bool,
) -> Result<StructuredOutput, OutputValidationError> {
    if truncated {
        return Err(OutputValidationError::new(
            "truncated_response",
            "响应因长度限制被截断，视为解析失败",
        ));
    }
    if let Some(err) = classify_refusal(raw) {
        return Err(err);
    }
    let text = raw.trim();
    // 6.7：只输出一个 JSON 对象，不得有前后缀文字。
    let value: Value = serde_json::from_str(text)
        .map_err(|e| OutputValidationError::new("invalid_json", format!("JSON 解析失败：{}", e)))?;
    let obj = value.as_object()
        .ok_or_else(|| OutputValidationError::new("not_json_object", "响应必须是单个 JSON 对象"))?;

    if !spec.alive || !spec.can_act {
        return Err(OutputValidationError::new(
            "character_incapable",
            format!("角色 {} 已死亡或失去行动能力", spec.role_id),
        ));
    }

    let comm = obj.get("communication");
    let action = obj.get("action");
    let needs_comm = matches!(spec.call_type, CallType::Communication | CallType::PrivateReply);
    let needs_action = spec.call_type == CallType::Action;

    if needs_comm {
        if is_null_or_absent(comm) {
            return Err(OutputValidationError::new("missing_required_field", "communication 必填"));
        }
        if !is_null_or_absent(action) {
            return Err(OutputValidationError::new("unexpected_field", "通讯阶段不得提交 action"));
        }
    }
    if needs_action {
        if is_null_or_absent(action) {
            return Err(OutputValidationError::new("missing_required_field", "action 必填"));
        }
        if !is_null_or_absent(comm) {
            return Err(OutputValidationError::new("unexpected_field", "行动阶段不得提交 communication"));
        }
    }

    let communication = if is_null_or_absent(comm) {
        None
    } else {
        let c = comm.unwrap().as_object()
            .ok_or_else(|| OutputValidationError::new("communication_count_exceeded", "communication 必须是单个对象"))?;
        let channel = match c.get("channel").and_then(Value::as_str) {
            Some("public") => CommunicationChannel::Public,
            Some("private") => CommunicationChannel::Private,
            _ => return Err(OutputValidationError::new("invalid_channel", "channel 必须为 public 或 private")),
        };
        let target_id = c.get("target_id").and_then(Value::as_str).map(str::to_string);
        if spec.call_type == CallType::PrivateReply && channel != CommunicationChannel::Private {
            return Err(OutputValidationError::new("invalid_channel", "私聊回应阶段只能使用 private 通道"));
        }
        if spec.call_type == CallType::Communication && channel == CommunicationChannel::Public
            && target_id.is_some()
        {
            return Err(OutputValidationError::new("invalid_public_target", "公开通讯不得指定私聊目标"));
        }
        if channel == CommunicationChannel::Private {
            let t = target_id.as_deref()
                .ok_or_else(|| OutputValidationError::new("invalid_private_target", "私聊必须指定 target_id"))?;
            if t == spec.role_id || !spec.known_roles.iter().any(|r| r == t) {
                return Err(OutputValidationError::new("invalid_private_target", format!("私聊目标 {} 不合法", t)));
            }
        }
        let body = c.get("body").and_then(Value::as_str)
            .ok_or_else(|| OutputValidationError::new("missing_required_field", "communication.body 必填"))?
            .trim().to_string();
        if body.is_empty() {
            return Err(OutputValidationError::new("missing_required_field", "communication.body 不得为空"));
        }
        if has_result_claim(&body) {
            return Err(OutputValidationError::new("result_claim_forbidden", "不得宣布检定结果或数值"));
        }
        Some(CommunicationOutput { channel, target_id, body })
    };

    let action = if is_null_or_absent(action) {
        None
    } else {
        let a = action.unwrap().as_object()
            .ok_or_else(|| OutputValidationError::new("invalid_action", "action 必须是单个对象"))?;
        let action_id = a.get("action_id").and_then(Value::as_str)
            .ok_or_else(|| OutputValidationError::new("missing_required_field", "action.action_id 必填"))?
            .to_string();
        if !spec.legal_action_ids.iter().any(|x| x == &action_id) {
            return Err(OutputValidationError::new("invalid_action_id", format!("action_id {} 不在当前动作集", action_id)));
        }
        let target_id = a.get("target_id").and_then(Value::as_str).map(str::to_string);
        if let Some(allowed) = spec.legal_targets.get(&action_id) {
            if !allowed.is_empty() {
                let t = target_id.as_deref().ok_or_else(|| {
                    OutputValidationError::new("invalid_target_or_params", format!("动作 {} 需要合法目标", action_id))
                })?;
                if !allowed.iter().any(|x| x == t) {
                    return Err(OutputValidationError::new("invalid_target_or_params", format!("目标 {} 不适用动作 {}", t, action_id)));
                }
            }
        }
        let params = match a.get("params") {
            None => BTreeMap::new(),
            Some(v) => v.as_object()
                .ok_or_else(|| OutputValidationError::new("invalid_target_or_params", "action.params 必须是对象"))?
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        };
        let intent = a.get("intent").and_then(Value::as_str)
            .ok_or_else(|| OutputValidationError::new("missing_required_field", "action.intent 必填"))?
            .trim().to_string();
        if intent.is_empty() {
            return Err(OutputValidationError::new("missing_required_field", "action.intent 不得为空"));
        }
        if has_result_claim(&intent) {
            return Err(OutputValidationError::new("result_claim_forbidden", "不得宣布检定结果或数值"));
        }
        Some(ActionOutput { action_id, target_id, params, intent })
    };

    fn opt_str(obj: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
        obj.get(key).and_then(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }

    Ok(StructuredOutput {
        internal_reasoning_summary: opt_str(obj, "internal_reasoning_summary"),
        communication,
        action,
        emotion_or_attitude: opt_str(obj, "emotion_or_attitude"),
        confidence_or_uncertainty: opt_str(obj, "confidence_or_uncertainty"),
    })
}

/// 拒绝明确宣布检定结果与数值的声明；一般叙事结果声明由 Engine 侧剥离（14.4）。
fn has_result_claim(text: &str) -> bool {
    let banned = ["检定成功", "检定失败", "骰点", "判定成功", "判定失败", "我宣布成功"];
    banned.iter().any(|b| text.contains(b))
}
