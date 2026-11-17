use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::test]
async fn preserves_vectored_writes_and_sends_buffers_in_order() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a porta deveria abrir");
    let address = listener.local_addr().expect("o endereço deveria existir");
    let mut client = TcpStream::connect(address)
        .await
        .expect("o cliente deveria conectar");
    let (socket, _) = listener.accept().await.expect("o socket deveria chegar");
    let limit = ConnectionLimit::default();
    let (mut connection, ()) = limit
        .accept(socket, ())
        .await
        .expect("deveria haver capacidade");

    assert!(connection.is_write_vectored());
    let mut buffers = [IoSlice::new(b"cabecalhos\r\n\r\n"), IoSlice::new(b"corpo")];
    let mut remaining = buffers.as_mut_slice();
    while !remaining.is_empty() {
        let written = connection
            .write_vectored(remaining)
            .await
            .expect("a escrita vetorizada deveria funcionar");
        assert!(written > 0, "a escrita deveria progredir");
        IoSlice::advance_slices(&mut remaining, written);
    }
    connection
        .shutdown()
        .await
        .expect("a escrita deveria encerrar");

    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .expect("o cliente deveria receber todos os buffers");
    assert_eq!(received, b"cabecalhos\r\n\r\ncorpo");
    drop(connection);
    assert_eq!(limit.0.available_permits(), MAX_CONNECTIONS);
}

#[tokio::test]
async fn clones_share_64_slots_and_dropping_a_socket_releases_capacity() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a porta deveria abrir");
    let address = listener.local_addr().expect("o endereço deveria existir");
    let limit = ConnectionLimit::default();
    let mut clients = Vec::new();
    let mut connections = Vec::new();

    for _ in 0..64 {
        clients.push(
            TcpStream::connect(address)
                .await
                .expect("o cliente deveria conectar"),
        );
        let (socket, _) = listener.accept().await.expect("o socket deveria chegar");
        let (connection, ()) = limit
            .clone()
            .accept(socket, ())
            .await
            .expect("deveria haver capacidade");
        connections.push(connection);
    }
    let _extra = TcpStream::connect(address)
        .await
        .expect("o cliente deveria conectar");
    let (socket, _) = listener.accept().await.expect("o socket deveria chegar");
    assert!(limit.clone().accept(socket, ()).await.is_err());

    drop(connections.pop().expect("deveria existir uma conexão"));
    let _replacement = TcpStream::connect(address)
        .await
        .expect("o cliente deveria conectar");
    let (socket, _) = listener.accept().await.expect("o socket deveria chegar");
    let (replacement, ()) = limit
        .accept(socket, ())
        .await
        .expect("a vaga deveria ser liberada");
    connections.push(replacement);
    drop(connections);
    assert_eq!(limit.0.available_permits(), 64);
}
