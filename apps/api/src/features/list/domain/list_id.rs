use std::{fmt, str::FromStr};

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListId(Uuid);

impl ListId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl FromStr for ListId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value).map(Self)
    }
}

impl fmt::Display for ListId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_a_uuid_without_changing_its_identity() {
        let value = "550e8400-e29b-41d4-a716-446655440000";
        let id: ListId = value.parse().expect("o UUID de teste deveria ser válido");

        assert_eq!(id.to_string(), value);
        assert_eq!(
            id.to_string()
                .parse::<ListId>()
                .expect("o ID formatado deveria poder ser interpretado novamente"),
            id
        );
    }

    #[test]
    fn rejects_invalid_uuid() {
        assert!("invalid-id".parse::<ListId>().is_err());
    }
}
