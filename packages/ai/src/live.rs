// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.4 / 6.5 live provider 传输层：OpenAI-compatible chat/completions。
//! 默认实现走本机 curl（不新增第三方 crate，保证 cargo test --offline 可编译）；
//! 测试可注入 MockTransport，实现完全断网。

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::context::estimate_tokens;
use crate::output::FailureCategory;

#[derive(Debug, Clone)]
pub struct LiveRequest {
    pub system_prompt: String,
    pub user_prompt: String,
    pub model: String,
    pub max_tokens: u32,
    pub timeout_seconds: u32,
    pub api_key: String,
    pub base_url: String,
    pub model_parameters: Value,
    pub request_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct LiveResponse {
    pub text: String,
    pub truncated: bool,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportError {
    pub category: FailureCategory,
    pub message: String,
}

pub trait Transport: Send {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError>;
}

/// 通过 curl 发送 live 请求；密钥通过 curl --config - 的 stdin 传入，不出现在 argv。
#[derive(Debug, Clone, Default)]
pub struct CurlTransport;

/// curl 配置双引号内反斜杠也会转义，JSON 必须完整保留到达服务器。
fn config_value(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn transport_error(category: FailureCategory, message: impl Into<String>) -> TransportError {
    TransportError { category, message: message.into() }
}

impl Transport for CurlTransport {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        if req.api_key.trim().is_empty() {
            return Err(TransportError {
                category: FailureCategory::AuthFailure,
                message: "缺少 API 密钥（请设置环境变量 MGS_AI_API_KEY）".into(),
            });
        }
        let base = req.base_url.trim().trim_end_matches('/');
        if !(base.starts_with("http://") || base.starts_with("https://"))
            || base.chars().any(char::is_control) || req.api_key.chars().any(char::is_control)
        {
            return Err(transport_error(FailureCategory::NetworkError, "AI 服务地址或密钥格式无效"));
        }
        let url = format!("{base}/chat/completions");
        let mut body = serde_json::Map::new();
        body.insert("model".into(), Value::String(req.model.clone()));
        body.insert("max_tokens".into(), Value::from(req.max_tokens));
        body.insert("messages".into(), serde_json::json!([
            {"role": "system", "content": req.system_prompt},
            {"role": "user", "content": req.user_prompt}
        ]));
        if let Value::Object(params) = &req.model_parameters {
            for (k, v) in params {
                body.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        let body_text = serde_json::to_string(&Value::Object(body))
            .map_err(|e| TransportError { category: FailureCategory::NetworkError, message: e.to_string() })?;

        // 每次请求独占一对管道。即使多份存档的角色、回合、序号完全相同，也不会互读临时文件。
        let config = format!(
            "url = \"{}\"\nheader = \"Authorization: Bearer {}\"\n\
             header = \"Content-Type: application/json\"\ndata-binary = \"{}\"\n",
            config_value(&url), config_value(&req.api_key), config_value(&body_text),
        );
        let mut command = Command::new("curl");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let mut child = command
            .arg("--disable") // 不加载用户 curlrc，避免额外重试、转发或写日志。
            .args(["--silent", "--globoff", "--proto", "=http,https", "--config", "-"])
            .arg("--max-time").arg(req.timeout_seconds.max(1).to_string())
            .arg("--connect-timeout").arg(req.timeout_seconds.clamp(1, 5).to_string())
            .args(["--write-out", "\n%{http_code}"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| transport_error(FailureCategory::NetworkError, format!("无法启动 curl：{e}")))?;
        // 写完立即关闭 stdin，curl 才会结束读取 --config -。
        let write_ok = child.stdin.take().is_some_and(|mut pipe| pipe.write_all(config.as_bytes()).is_ok());
        let output = child.wait_with_output()
            .map_err(|e| transport_error(FailureCategory::NetworkError, format!("等待 curl 失败：{e}")))?;
        if !output.status.success() || !write_ok {
            let category = if output.status.code() == Some(28) {
                FailureCategory::RequestTimeout
            } else {
                FailureCategory::NetworkError
            };
            return Err(transport_error(category, format!("curl 退出码 {:?}", output.status.code())));
        }

        let raw = std::str::from_utf8(&output.stdout)
            .map_err(|_| transport_error(FailureCategory::StructuredOutputError, "响应不是 UTF-8"))?;
        let (body, status) = raw.rsplit_once('\n')
            .ok_or_else(|| transport_error(FailureCategory::NetworkError, "未收到 HTTP 状态码"))?;
        let category = match status.trim() {
            "401" | "403" => Some(FailureCategory::AuthFailure),
            "408" | "504" => Some(FailureCategory::RequestTimeout),
            "429" => Some(FailureCategory::RateLimited),
            "200" => None,
            _ => Some(FailureCategory::NetworkError),
        };
        if let Some(category) = category {
            return Err(transport_error(category, format!("HTTP {}", status.trim())));
        }

        let value: Value = serde_json::from_str(body).map_err(|_| {
            transport_error(FailureCategory::StructuredOutputError, "API 响应不是有效的 JSON")
        })?;
        let choice = &value["choices"][0];
        let message = &choice["message"];
        let text = if !message["refusal"].is_null() || choice["finish_reason"] == "content_filter" {
            r#"{"refusal":true}"#.to_string()
        } else {
            message["content"].as_str().unwrap_or_default().to_string()
        };
        let usage = &value["usage"];
        Ok(LiveResponse {
            truncated: choice["finish_reason"] == "length",
            input_tokens: usage["prompt_tokens"].as_u64().unwrap_or_else(|| {
                u64::from(estimate_tokens(&req.system_prompt)) + u64::from(estimate_tokens(&req.user_prompt))
            }),
            output_tokens: usage["completion_tokens"].as_u64()
                .unwrap_or_else(|| u64::from(estimate_tokens(&text))),
            text,
        })
    }
}
