use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDescription(String);

#[derive(Debug, Error)]
pub enum TaskDescriptionError {
    #[error(
        "a descrição não pode exceder {} caracteres",
        TaskDescription::MAX_LENGTH
    )]
    TooLong,
}

impl TaskDescription {
    pub const MAX_LENGTH: usize = 5_000;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl TryFrom<String> for TaskDescription {
    type Error = TaskDescriptionError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.chars().count() > Self::MAX_LENGTH {
            return Err(TaskDescriptionError::TooLong);
        }
        Ok(Self(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_description_formatting() {
        let text = "  Comprar frutas\nComparar preços  ";
        let description =
            TaskDescription::try_from(text.to_string()).expect("a descrição deveria ser válida");
        assert_eq!(description.as_str(), text);
    }

    #[test]
    fn accepts_empty_description() {
        let description =
            TaskDescription::try_from(String::new()).expect("a descrição vazia deveria ser válida");
        assert!(description.as_str().is_empty());
    }
    #[test]
    fn enforces_unicode_length_without_trimming() {
        let text = "🦀".repeat(TaskDescription::MAX_LENGTH);
        let description =
            TaskDescription::try_from(text.clone()).expect("o limite deveria ser aceito");
        assert_eq!(description.as_str(), text);
        assert!(matches!(
            TaskDescription::try_from(format!("{text} ")),
            Err(TaskDescriptionError::TooLong)
        ));
    }
}
