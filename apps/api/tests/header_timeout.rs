#![cfg(unix)]

use nix::sys::signal::Signal;

use std::{
    io::{BufReader, Read, Write},
    net::TcpStream,
    thread,
    time::Duration,
};

#[path = "support/http.rs"]
mod http;
#[path = "support/server.rs"]
mod server;
mod support;
use http::read_response;

use server::TestServer;

fn assert_header_timeout(mut stream: TcpStream) {
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .expect("o timeout de leitura deveria ser configurado");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("o servidor deveria encerrar a conexão antes do timeout de leitura");

    // O timeout ocorre antes do Router e pode encerrar sem uma resposta HTTP.
    assert!(
        response.is_empty() || response.starts_with("HTTP/1.1 408"),
        "a requisição incompleta não deveria ser processada: {response}"
    );
}

fn stop_server(mut server: TestServer) {
    server.assert_running();
    server.signal(Signal::SIGTERM);
    server.assert_successful_exit();
}

#[test]
fn closes_idle_connections_and_incomplete_headers() {
    let server = TestServer::start();
    let idle = server.connect();
    let mut incomplete = server.connect();
    incomplete
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nX-Incomplete: ")
        .expect("os cabeçalhos parciais deveriam ser enviados");

    assert_header_timeout(idle);
    assert_header_timeout(incomplete);
    stop_server(server);
}

#[test]
fn receiving_header_chunks_does_not_reset_deadline() {
    let server = TestServer::start();
    let mut stream = server.connect();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nX-Incomplete: ")
        .expect("os cabeçalhos parciais deveriam ser enviados");

    for _ in 0..3 {
        thread::sleep(Duration::from_secs(3));
        stream
            .write_all(b"a")
            .expect("o cabeçalho deveria continuar sendo recebido antes de 10 segundos");
    }

    // Reiniciar o prazo a cada envio manteria a conexão aberta até o segundo 19.
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("o timeout de leitura deveria ser configurado");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("o envio de partes não deveria prolongar o prazo dos cabeçalhos");
    assert!(response.is_empty() || response.starts_with("HTTP/1.1 408"));
    stop_server(server);
}

#[test]
fn headers_and_body_have_independent_deadlines() {
    let server = TestServer::start();
    let mut stream = server.connect();
    let body = r#"{"name":"Compras"}"#;
    write!(
        stream,
        "POST /lists HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    )
    .expect("os cabeçalhos parciais deveriam ser enviados");

    thread::sleep(Duration::from_secs(6));
    stream
        .write_all(b"\r\n")
        .expect("os cabeçalhos deveriam terminar antes do prazo");
    thread::sleep(Duration::from_secs(6));
    stream
        .write_all(body.as_bytes())
        .expect("o corpo deveria terminar dentro do seu próprio prazo");

    let response = read_response(&mut BufReader::new(stream));
    assert_eq!(response.status, 201);
    assert!(response.body.contains(r#""name":"Compras""#));
    stop_server(server);
}

#[test]
fn applies_header_deadline_to_reused_connections() {
    let server = TestServer::start();
    let mut stream = server.connect();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .expect("a primeira requisição deveria ser enviada");

    let mut reader = BufReader::new(stream);
    let response = read_response(&mut reader);
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "API funcionando");

    reader
        .get_mut()
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nX-Incomplete: ")
        .expect("a segunda requisição deveria iniciar na mesma conexão");
    assert_header_timeout(reader.into_inner());
    stop_server(server);
}
