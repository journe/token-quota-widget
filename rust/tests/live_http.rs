use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use token_quota_rust::config::ProviderConfig;
use token_quota_rust::domain::model::QuotaLoadState;
use token_quota_rust::provider::http::UreqClient;
use token_quota_rust::provider::onetoken;

fn serve_once(status: u16, body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("本地端口应可监听");
    let address = listener.local_addr().expect("应可读取监听地址");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("应接受一次连接");
        let mut buffer = [0_u8; 8192];
        let read = stream.read(&mut buffer).expect("应读取请求");
        let request = String::from_utf8_lossy(&buffer[..read]).to_string();
        let response = format!(
            "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).expect("应写入响应");
        request
    });
    (format!("http://{address}"), handle)
}

#[test]
fn ureq_client_performs_real_http_request() {
    let (base_url, server) = serve_once(
        200,
        r#"{"quota":{"remaining":88.8,"used":11.2,"limit":100},"usage":{"today":{"total_tokens":120},"total":{"total_tokens":240}}}"#,
    );
    let config = ProviderConfig {
        id: "local".into(),
        name: "本地".into(),
        provider_type: "onetoken".into(),
        base_url,
        endpoint: "/quota".into(),
        api_key: "test-key".into(),
        ..ProviderConfig::default()
    };

    let snapshot = onetoken::fetch(&UreqClient::new(), &config);
    assert_eq!(snapshot.state, QuotaLoadState::Success);
    assert_eq!(snapshot.remaining_amount, Some(88.8));
    assert_eq!(
        snapshot.today_usage.as_ref().unwrap().total_tokens,
        Some(120)
    );

    let request = server.join().expect("服务器线程应结束");
    assert!(request.starts_with("GET /quota?days=30&timezone=Asia%2FShanghai"));
    assert!(request.contains("Authorization: Bearer test-key"));
}

#[test]
fn ureq_client_surfaces_http_errors() {
    let (base_url, server) = serve_once(401, "{}");
    let config = ProviderConfig {
        id: "local".into(),
        name: "本地".into(),
        provider_type: "onetoken".into(),
        base_url,
        endpoint: "/quota".into(),
        api_key: "test-key".into(),
        ..ProviderConfig::default()
    };
    let snapshot = onetoken::fetch(&UreqClient::new(), &config);
    assert_eq!(
        snapshot.state,
        QuotaLoadState::Error("认证失败，请检查 API Key".into())
    );
    server.join().expect("服务器线程应结束");
}
