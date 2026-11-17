#![cfg(unix)]

use nix::sys::signal::Signal;

use std::{
    io::{self, BufReader, Read, Write},
    net::TcpStream,
    time::Duration,
};

#[path = "support/http.rs"]
mod http;
#[path = "support/server.rs"]
mod server;
mod support;
use http::read_response;
use server::TestServer;

fn health(client: &mut BufReader<TcpStream>, close: bool) {
    write!(
        client.get_mut(),
        "GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: {}\r\n\r\n",
        if close { "close" } else { "keep-alive" }
    )
    .expect("a requisição deveria ser enviada");
    let response = read_response(client);
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "API funcionando");
}

#[test]
fn keeps_64_connections_rejects_excess_and_reuses_released_capacity() {
    let mut server = TestServer::start();
    let mut clients = Vec::new();
    for _ in 0..64 {
        let mut client = BufReader::new(server.connect());
        health(&mut client, false);
        clients.push(client);
    }
    let mut extra = server.connect();
    extra
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("o timeout deveria ser configurado");
    let mut byte = [0];
    match extra.read(&mut byte) {
        Ok(0) => {}
        Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {}
        other => panic!("a conexão excedente deveria ser encerrada imediatamente: {other:?}"),
    }

    let mut closing = clients.pop().expect("deveria haver uma conexão");
    health(&mut closing, true);
    assert_eq!(
        closing.read(&mut byte).expect("a conexão deveria encerrar"),
        0
    );
    let mut replacement = BufReader::new(server.connect());
    health(&mut replacement, true);
    drop(clients);
    server.assert_running();
    server.signal(Signal::SIGTERM);
    server.assert_successful_exit();
}
