#![cfg(unix)]

use nix::sys::signal::Signal;

use std::io::{BufReader, Write};

#[path = "support/http.rs"]
mod http;
#[path = "support/server.rs"]
mod server;
mod support;
use http::read_response;

use server::TestServer;

#[test]
fn sigint_shuts_down_idle_server_successfully() {
    let mut server = TestServer::start();

    server.signal(Signal::SIGINT);
    server.wait_for_log("encerramento solicitado");
    server.assert_successful_exit();
}

#[test]
fn sigterm_waits_for_in_flight_request_to_finish() {
    let mut server = TestServer::start();
    let mut stream = server.connect();
    let body = r#"{"name":"Compras"}"#;

    write!(stream,
        "POST /lists HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nExpect: 100-continue\r\nConnection: close\r\n\r\n", body.len()
    ).expect("os cabeçalhos deveriam ser enviados");

    // O 100 Continue confirma que o handler está aguardando o corpo da requisição.
    let mut reader = BufReader::new(stream);
    assert_eq!(read_response(&mut reader).status, 100);

    server.signal(Signal::SIGTERM);
    server.wait_for_log("encerramento solicitado");
    server.assert_running();

    reader
        .get_mut()
        .write_all(body.as_bytes())
        .expect("o corpo deveria ser enviado");
    let response = read_response(&mut reader);
    assert_eq!(response.status, 201);
    assert!(response.body.contains(r#""name":"Compras""#));
    server.assert_successful_exit();
}
