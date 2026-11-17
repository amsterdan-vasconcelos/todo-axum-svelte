use super::*;

#[test]
fn parses_explicit_origins_separated_by_commas() {
    let config: CorsConfig = " https://todo.example.com, http://localhost:3000 "
        .parse()
        .expect("as origens deveriam ser válidas");

    assert_eq!(
        config.origins,
        ["https://todo.example.com", "http://localhost:3000"]
    );
}

#[test]
fn rejects_empty_configuration() {
    assert!(matches!(
        " ".parse::<CorsConfig>(),
        Err(CorsConfigError::EmptyOrigins)
    ));
}

#[test]
fn rejects_invalid_origins_before_building_layer() {
    for origin in [
        "*",
        "null",
        "localhost:5173",
        "ftp://localhost",
        "http://:5173",
        "http://localhost:abc",
        "http://localhost:99999",
        "http://localhost:",
        "http:///localhost",
        "http://local host:5173",
        "http://local\thost:5173",
        "http://localhost:5173\\tasks",
        "http://localhost:5173/",
        "http://localhost:5173/tasks",
        "http://localhost:5173/tasks/..",
        "http://localhost:5173?",
        "http://localhost:5173#",
        "http://localhost:5173?query=1",
        "http://localhost:5173#fragment",
        "http://user:password@localhost:5173",
        "http://@localhost:5173",
        "http://localhost:5173,",
        "http://localhost:5173\nX-Header: invalid",
    ] {
        assert!(origin.parse::<CorsConfig>().is_err(), "{origin:?}");
    }
}

#[test]
fn normalizes_origins_to_browser_representation() {
    for (input, expected) in [
        ("http://LOCALHOST:80", "http://localhost"),
        ("HTTPS://TODO.EXAMPLE.COM:443", "https://todo.example.com"),
        ("http://localhost:5173", "http://localhost:5173"),
        ("http://[::1]:80", "http://[::1]"),
        ("http://[::1]:5173", "http://[::1]:5173"),
    ] {
        let config: CorsConfig = input.parse().expect("a origem deveria ser válida");
        assert_eq!(config.origins, [expected], "{input}");
    }
}
