#![cfg(unix)]

use nix::sys::signal::Signal;

use std::io::{BufReader, Write};

#[path = "support/http.rs"]
mod http;
#[path = "support/server.rs"]
mod server;
mod support;
use http::{HttpResponse, read_response};

use server::TestServer;

fn request(server: &TestServer, request: &str) -> HttpResponse {
    let mut stream = server.connect();
    stream
        .write_all(request.as_bytes())
        .expect("a requisição deveria ser enviada");
    read_response(&mut BufReader::new(stream))
}

#[test]
fn rejects_untrusted_destinations_over_tcp_without_creating_lists() {
    let mut server = TestServer::start();
    for request_text in [
        "GET /lists HTTP/1.1\r\nHost: attacker.example\r\nConnection: close\r\n\r\n",
        "GET /lists HTTP/1.1\r\nHost: localhost.attacker.example\r\nConnection: close\r\n\r\n",
        "GET /lists HTTP/1.1\r\nHost: attacker.example\r\nX-Forwarded-Host: localhost\r\nOrigin: http://localhost:5173\r\nConnection: close\r\n\r\n",
    ] {
        let response = request(&server, request_text);
        assert!(response.status == 403, "{}", response.body);
        assert!(
            response.body.contains(r#""code":"host_not_allowed""#),
            "{}",
            response.body
        );
        assert!(
            !response.body.contains("API_ALLOWED_HOSTS"),
            "{}",
            response.body
        );
    }
    let body = r#"{"name":"Indevida"}"#;
    let response = request(
        &server,
        &format!(
            "POST /lists HTTP/1.1\r\nHost: attacker.example\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert!(response.status == 403, "{}", response.body);

    let response = request(
        &server,
        "GET http://attacker.example/lists HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(response.status == 400, "{}", response.body);

    let response = request(
        &server,
        "GET /lists HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(response.status == 200, "{}", response.body);
    assert!(response.body.contains(r#""items":[]"#), "{}", response.body);

    server.assert_running();
    server.signal(Signal::SIGTERM);
    server.assert_successful_exit();
}
