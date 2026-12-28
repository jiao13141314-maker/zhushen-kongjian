// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.4 / 6.5 live provider 传输层：OpenAI-compatible chat/completions。
//! 默认实现走本机 curl（不新增第三方 crate，保证 cargo test --offline 可编译）；
//! 测试可注入 MockTransport，实现完全断网。

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::fixture::redact_text;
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

pub trait Transport {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError>;
}

/// 通过 curl 发送 live 请求；密钥通过 curl --config - 的 stdin 传入，不出现在 argv。
#[derive(Debug, Clone, Default)]
pub struct CurlTransport;

impl Transport for CurlTransport {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        if req.api_key.trim().is_empty() {
            return Err(TransportError {
                category: FailureCategory::AuthFailure,
                message: "缺少 API 密钥（请设置环境变量 MGS_AI_API_KEY）".into(),
            });
        }
        let url = format!("{}/chat/completions", req.base_url.trim_end_matches('/'));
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

        let dir = std::env::temp_dir();
        let safe_id: String = req.request_id.chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let body_file = dir.join(format!("mgs_req_{}.json", safe_id));
        let out_file = dir.join(format!("mgs_resp_{}.json", safe_id));
        std::fs::write(&body_file, &body_text)
            .map_err(|e| TransportError { category: FailureCategory::NetworkError, message: e.to_string() })?;

        let config = format!(
            "url = \"{}\"\nheader = \"Authorization: Bearer {}\"\nheader = \"Content-Type: application/json\"\n",
            url.replace('"', "\\\""),
            req.api_key.replace('"', "\\\"")
        );
        let timeout = req.timeout_seconds.max(1).to_string();
        let connect_timeout = req.timeout_seconds.clamp(1, 5).to_string();
        let mut curl = Command::new("curl");
        curl.arg("--silent")
            .arg("--show-error")
            .arg("--config").arg("-")
            .arg("--max-time").arg(&timeout)
            .arg("--connect-timeout").arg(&connect_timeout)
            .arg("--data-binary").arg(format!("@{}", body_file.display()))
            .arg("--output").arg(&out_file)
            .arg("--write-out").arg("%{http_code}")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // 桌面 GUI 进程每回合会调用 curl 发 AI 请求。Windows 下不设 CREATE_NO_WINDOW
        // 时，每次调用都会弹出一个控制台窗口并随请求结束消失（反复闪框）。
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            curl.creation_flags(0x08000000);
        }
        let result = curl.spawn();

        let mut child = match result {
            Ok(c) => c,
            Err(e) => {
                let _ = std::fs::remove_file(&body_file);
                return Err(TransportError {
                    category: FailureCategory::NetworkError,
                    message: format!("无法启动 curl：{}", e),
                });
            }
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(config.as_bytes());
        }
        let output = match child.wait_with_output() {
            Ok(o) => o,
            Err(e) => {
                let _ = std::fs::remove_file(&body_file);
                return Err(TransportError {
                    category: FailureCategory::NetworkError,
                    message: format!("等待 curl 失败：{}", e),
                });
            }
        };
        let _ = std::fs::remove_file(&body_file);
        let status = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let stderr = redact_text(&String::from_utf8_lossy(&output.stderr));

        if !output.status.success() {
            let _ = std::fs::remove_file(&out_file);
            let category = if output.status.code() == Some(28) {
                FailureCategory::RequestTimeout
            } else {
                FailureCategory::NetworkError
            };
            return Err(TransportError {
                category,
                message: format!("curl 退出码 {:?}；{}", output.status.code(), stderr).trim().to_string(),
            });
        }
        let http_error = match status.as_str() {
            "401" | "403" => Some(FailureCategory::AuthFailure),
            "429" => Some(FailureCategory::RateLimited),
            "200" => None,
            _ => Some(FailureCategory::NetworkError),
        };
        if let Some(category) = http_error {
            let _ = std::fs::remove_file(&out_file);
            return Err(TransportError {
                category,
                message: format!("HTTP {}；{}", status, stderr).trim().to_string(),
            });
        }

        let raw = std::fs::read_to_string(&out_file).unwrap_or_default();
        let _ = std::fs::remove_file(&out_file);
        let value: Value = serde_json::from_str(&raw).map_err(|e| TransportError {
            category: FailureCategory::StructuredOutputError,
            message: format!("API 响应 JSON 解析失败：{}", e),
        })?;
        let choice = value.get("choices").and_then(Value::as_array).and_then(|a| a.first());
        let text = choice
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let truncated = choice
            .and_then(|c| c.get("finish_reason"))
            .and_then(Value::as_str) == Some("length");
        let usage = value.get("usage");
        Ok(LiveResponse {
            text,
            truncated,
            input_tokens: usage.and_then(|u| u.get("prompt_tokens")).and_then(Value::as_u64).unwrap_or(0),
            output_tokens: usage.and_then(|u| u.get("completion_tokens")).and_then(Value::as_u64).unwrap_or(0),
        })
    }
}
