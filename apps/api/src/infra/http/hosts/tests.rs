use super::*;

#[test]
fn defaults_allow_only_local_hosts() {
    let config = HostsConfig::default();
    let expected = ["localhost", "127.0.0.1", "[::1]"]
        .map(|host| host.parse::<Hostname>().expect("o host deveria ser válido"));
    assert_eq!(config.hosts.as_ref(), &expected);
}

#[test]
fn parses_explicit_hosts_and_normalizes_names_and_addresses() {
    let config = " TODO.EXAMPLE., [0:0:0:0:0:0:0:1], 127.0.0.1 "
        .parse::<HostsConfig>()
        .expect("a configuração deveria ser válida");
    let expected = ["todo.example", "[::1]", "127.0.0.1"]
        .map(|host| host.parse::<Hostname>().expect("o host deveria ser válido"));
    assert_eq!(config.hosts.as_ref(), &expected);
}

#[test]
fn rejects_empty_configuration_and_invalid_hosts() {
    for value in ["", "   "] {
        assert!(matches!(
            value.parse::<HostsConfig>(),
            Err(HostsConfigError::EmptyHosts)
        ));
    }
    for value in [
        "*",
        "*.example.com",
        "http://localhost",
        "localhost/path",
        "localhost?query",
        "localhost#fragment",
        "user@localhost",
        "localhost:8000",
        "[::1]:8000",
        "::1",
        "[invalid]",
        "localhost:",
        "localhost,,todo.example",
        "localhost,",
        "%6cocalhost",
        "local host",
        ".",
        "localhost..",
    ] {
        assert!(
            value.parse::<HostsConfig>().is_err(),
            "configuração aceita: {value}"
        );
    }
}
