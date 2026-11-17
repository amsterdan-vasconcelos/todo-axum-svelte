use std::{
    io::{BufRead, BufReader},
    net::{SocketAddr, TcpStream},
    process::{Child, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

use crate::support::TestDirectory;
use nix::{
    sys::signal::{Signal, kill},
    unistd::Pid,
};

const TIMEOUT: Duration = Duration::from_secs(5);

pub(super) struct TestServer {
    child: Child,
    logs: Receiver<String>,
    address: SocketAddr,
    _directory: TestDirectory,
}

impl TestServer {
    pub(super) fn start() -> Self {
        let directory = TestDirectory::new();
        let mut child = directory
            .command()
            .env("API_BIND_ADDRESS", "127.0.0.1:0")
            .env("DATABASE_PATH", ":memory:")
            .env("RUST_LOG", "info")
            .env("NO_COLOR", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("a API deveria iniciar");
        let stderr = child
            .stderr
            .take()
            .expect("stderr deveria estar disponível");
        let (sender, logs) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut server = Self {
            child,
            logs,
            address: SocketAddr::from(([127, 0, 0, 1], 0)),
            _directory: directory,
        };
        let log = server.wait_for_log("API iniciada");
        server.address = log
            .split("address=")
            .nth(1)
            .expect("o log deveria conter o endereço")
            .trim()
            .parse()
            .expect("o endereço deveria ser válido");
        server
    }

    pub(super) fn connect(&self) -> TcpStream {
        let stream =
            TcpStream::connect_timeout(&self.address, TIMEOUT).expect("a conexão deveria abrir");
        stream
            .set_read_timeout(Some(TIMEOUT))
            .expect("o timeout deveria ser configurado");
        stream
            .set_write_timeout(Some(TIMEOUT))
            .expect("o timeout deveria ser configurado");
        stream
    }

    pub(super) fn signal(&self, signal: Signal) {
        let pid = self
            .child
            .id()
            .try_into()
            .expect("o PID deveria caber em um inteiro de processo");
        kill(Pid::from_raw(pid), signal).expect("o sinal deveria ser enviado");
    }

    pub(super) fn wait_for_log(&self, message: &str) -> String {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let line = self
                .logs
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("o log esperado deveria chegar antes do timeout");
            if line.contains(message) {
                return line;
            }
        }
    }

    pub(super) fn assert_running(&mut self) {
        assert!(
            self.child
                .try_wait()
                .expect("o estado do processo deveria ser legível")
                .is_none()
        );
    }

    pub(super) fn assert_successful_exit(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(status) = self
                .child
                .try_wait()
                .expect("o processo deveria ser consultado")
            {
                assert_eq!(status.code(), Some(0));
                break;
            }
            assert!(
                Instant::now() < deadline,
                "o processo deveria encerrar antes do timeout"
            );
            thread::sleep(Duration::from_millis(10));
        }
        self.wait_for_log("API encerrada");
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
