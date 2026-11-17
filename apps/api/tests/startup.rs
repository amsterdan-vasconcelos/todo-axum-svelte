use std::{fs, net::TcpListener, process::Output};

mod support;
use support::TestDirectory;

fn assert_startup_failure(output: Output, expected: &[&str]) {
    let stderr = String::from_utf8(output.stderr).expect("stderr deveria ser texto válido");
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("não foi possível executar a API:"),
        "{stderr}"
    );
    assert!(stderr.contains("causado por:"), "{stderr}");
    assert!(!stderr.contains("panicked at"), "{stderr}");
    for message in expected {
        assert!(
            stderr.contains(message),
            "mensagem ausente: {message}; stderr: {stderr}"
        );
    }
}

#[test]
fn invalid_configuration_reports_variable_without_panicking() {
    for (variable, value) in [
        ("API_BIND_ADDRESS", "invalid"),
        ("API_ALLOWED_HOSTS", ""),
        ("API_ALLOWED_HOSTS", "*"),
        ("API_ALLOWED_HOSTS", "localhost:8000"),
        ("DATABASE_PATH", ""),
        ("CORS_ALLOWED_ORIGINS", ""),
        ("RUST_LOG", "["),
    ] {
        let directory = TestDirectory::new();
        let output = directory
            .command()
            .env(variable, value)
            .output()
            .expect("a API deveria ser executada");

        assert_startup_failure(output, &[variable]);
    }
}

#[test]
fn invalid_dotenv_reports_loading_error_without_panicking() {
    let directory = TestDirectory::new();
    fs::write(directory.path().join(".env"), "INVALID KEY=value\n")
        .expect("o arquivo de teste deveria ser criado");
    let output = directory
        .command()
        .output()
        .expect("a API deveria ser executada");

    assert_startup_failure(output, &["não foi possível carregar o arquivo .env"]);
}

#[test]
fn database_failure_reports_path_and_cause_without_panicking() {
    let directory = TestDirectory::new();
    let output = directory
        .command()
        .env("DATABASE_PATH", "missing/todo.db")
        .output()
        .expect("a API deveria ser executada");

    assert_startup_failure(
        output,
        &["não foi possível inicializar o banco em missing/todo.db"],
    );
}

#[test]
fn occupied_port_reports_address_and_cause_without_panicking() {
    let listener =
        TcpListener::bind("127.0.0.1:0").expect("a porta de teste deveria ser reservada");
    let address = listener
        .local_addr()
        .expect("o endereço deveria estar disponível");
    let directory = TestDirectory::new();
    let output = directory
        .command()
        .env("API_BIND_ADDRESS", address.to_string())
        .env("DATABASE_PATH", ":memory:")
        .output()
        .expect("a API deveria ser executada");

    assert_startup_failure(output, &["API_BIND_ADDRESS", &address.to_string()]);
}
