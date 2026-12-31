//! 用仅绑定回环地址的桩验证真正的 curl 传输，无外部模型、无用户配置。

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use maingodspace_ai::{CurlTransport, FailureCategory, LiveRequest, Transport};
use serde_json::{json, Value};

fn receive(stream: &mut TcpStream) -> Value {
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut reader = BufReader::new(stream);
    let mut header = String::new();
    let mut length = 0;
    loop {
        let mut line = String::new();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" { break }
        if let Some(size) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = size.trim().parse::<usize>().unwrap();
        }
        header.push_str(&line);
    }
    assert!(header.starts_with("POST /v1/chat/completions "));
    assert!(header.contains("Authorization: Bearer local-test"));
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    serde_json::from_slice(&body).unwrap()
}

fn mock(status: u16, count: usize) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/v1/", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        for _ in 0..count {
            let (mut stream, addr) = listener.accept().unwrap();
            assert!(addr.ip().is_loopback());
            let data = receive(&mut stream);
            assert_eq!(data["model"], "local");
            assert_eq!(data["temperature"], 0.4);
            assert_eq!(data["messages"][0]["content"], "系统\n指令");
            let msg = &data["messages"][1]["content"];
            let response = json!({
                "choices":[{"message":{"content":msg}, "finish_reason":"stop"}],
                "usage":{"prompt_tokens":29,"completion_tokens":9}
            }).to_string();
            write!(stream,
                "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
                response.len(), response).unwrap();
        }
    });
    (base, handle)
}

fn request(base_url: String) -> LiveRequest {
    LiveRequest {
        system_prompt: "系统\n指令".into(),
        user_prompt: "引号 \" 和反斜杠 \\，换行\r\n塔灯。".into(),
        model: "local".into(), max_tokens: 100, timeout_seconds: 5,
        api_key: "local-test".into(), base_url, model_parameters: json!({"temperature":0.4}),
        request_id: "shared-request-id".into(),
    }
}

#[test]
fn concurrent_calls_with_identical_ids_and_unicode_keep_their_own_bodies() {
    let (base, server) = mock(200, 3);
    let jobs: Vec<_> = (0..3).map(|id| {
        let mut req = request(base.clone());
        req.user_prompt.push_str(&format!("角色{id}{}", "字".repeat(2100)));
        std::thread::spawn(move || {
            let response = CurlTransport.send(&req).unwrap();
            assert_eq!(response.text, req.user_prompt);
            assert_eq!((response.input_tokens, response.output_tokens), (29, 9));
        })
    }).collect();
    for job in jobs { job.join().unwrap(); }
    server.join().unwrap();
}

#[test]
fn status_codes_are_classified_without_returning_the_server_body() {
    for (status, category) in [
        (401, FailureCategory::AuthFailure), (403, FailureCategory::AuthFailure),
        (429, FailureCategory::RateLimited), (500, FailureCategory::NetworkError),
        (504, FailureCategory::RequestTimeout),
    ] {
        let (base, server) = mock(status, 1);
        let err = CurlTransport.send(&request(base)).unwrap_err();
        assert_eq!(err.category, category);
        assert_eq!(err.message, format!("HTTP {status}"));
        server.join().unwrap();
    }
}
