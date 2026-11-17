use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListName(String);

#[derive(Debug, Error)]
pub enum ListNameError {
    #[error("o nome da lista não pode ser vazio")]
    Empty,

    #[error("o nome não pode exceder {} caracteres", ListName::MAX_LENGTH)]
    TooLong,
}

impl ListName {
    pub const MAX_LENGTH: usize = 100;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl TryFrom<String> for ListName {
    type Error = ListNameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let trimmed = value.trim();

        if trimmed.is_empty() {
            return Err(ListNameError::Empty);
        }

        if trimmed.chars().count() > Self::MAX_LENGTH {
            return Err(ListNameError::TooLong);
        }

        let name = if trimmed.len() == value.len() {
            value
        } else {
            trimmed.to_owned()
        };

        Ok(Self(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_name_and_preserves_internal_spaces() {
        let name = ListName::try_from("  Compras da semana  ".to_string())
            .expect("o nome de teste deveria ser válido");
        assert_eq!(name.as_str(), "Compras da semana");
    }

    #[test]
    fn rejects_empty_and_whitespace_only_names() {
        for value in ["", " ", "\t\n"] {
            assert!(matches!(
                ListName::try_from(value.to_string()),
                Err(ListNameError::Empty)
            ));
        }
    }
    #[test]
    fn enforces_unicode_length_after_trimming() {
        let text = "á".repeat(ListName::MAX_LENGTH);
        let name = ListName::try_from(format!("  {text}  ")).expect("o limite deveria ser aceito");
        assert_eq!(name.as_str(), text);
        assert!(matches!(
            ListName::try_from(format!("{text}á")),
            Err(ListNameError::TooLong)
        ));
    }
}
