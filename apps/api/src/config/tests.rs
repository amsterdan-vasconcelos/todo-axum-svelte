use super::*;
use std::net::SocketAddr;

mod inputs;

fn config_from(
    bind_address: Option<String>,
    database_path: Option<String>,
) -> Result<AppConfig, ConfigError> {
    AppConfig::from_values(Environment {
        bind_address,
        database_path,
        ..Environment::default()
    })
}

#[test]
fn uses_defaults_when_variables_are_absent() {
    let config = config_from(None, None).expect("os padrões deveriam ser válidos");

    assert_eq!(
        config.server.bind_address,
        SocketAddr::from(([127, 0, 0, 1], 8000))
    );
    assert_eq!(config.database.path, "todo.db");
}

#[test]
fn accepts_custom_address_and_database_path() {
    let config = config_from(Some("127.0.0.1:8001".into()), Some("dados/teste.db".into()))
        .expect("a configuração deveria ser válida");

    assert_eq!(config.server.bind_address.port(), 8001);
    assert_eq!(config.database.path, "dados/teste.db");
}

#[test]
fn overriding_one_value_keeps_the_other_default() {
    let config =
        config_from(Some("[::1]:8001".into()), None).expect("o endereço IPv6 deveria ser válido");
    assert!(config.server.bind_address.is_ipv6());
    assert_eq!(config.database.path, "todo.db");

    let config =
        config_from(None, Some(":memory:".into())).expect("o banco em memória deveria ser aceito");
    assert_eq!(config.server.bind_address.port(), 8000);
    assert_eq!(config.database.path, ":memory:");
}

#[test]
fn rejects_invalid_addresses_instead_of_using_default() {
    for address in [
        "",
        " ",
        "localhost:8000",
        "127.0.0.1",
        "127.0.0.1:99999",
        "invalid",
    ] {
        assert!(
            matches!(
                config_from(Some(address.into()), None),
                Err(ConfigError::InvalidBindAddress(_))
            ),
            "{address:?}"
        );
    }
}

#[test]
fn rejects_empty_database_path_instead_of_using_default() {
    for path in ["", " ", "\t\n"] {
        assert!(matches!(
            config_from(None, Some(path.into())),
            Err(ConfigError::EmptyDatabasePath)
        ));
    }
}
