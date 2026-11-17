use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskName(String);

#[derive(Debug, Error)]
pub enum TaskNameError {
    #[error("o nome da tarefa não pode ser vazio")]
    Empty,

    #[error("o nome não pode exceder {} caracteres", TaskName::MAX_LENGTH)]
    TooLong,
}

impl TaskName {
    pub const MAX_LENGTH: usize = 200;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl TryFrom<String> for TaskName {
    type Error = TaskNameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let trimmed = value.trim();

        if trimmed.is_empty() {
            return Err(TaskNameError::Empty);
        }

        if trimmed.chars().count() > Self::MAX_LENGTH {
            return Err(TaskNameError::TooLong);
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
        let name = TaskName::try_from("  Compras da semana  ".to_string())
            .expect("o nome de teste deveria ser válido");
        assert_eq!(name.as_str(), "Compras da semana");
    }

    #[test]
    fn rejects_empty_and_whitespace_only_names() {
        for value in ["", " ", "\t\n"] {
            assert!(matches!(
                TaskName::try_from(value.to_string()),
                Err(TaskNameError::Empty)
            ));
        }
    }
    #[test]
    fn enforces_unicode_length_after_trimming() {
        let text = "á".repeat(TaskName::MAX_LENGTH);
        let name = TaskName::try_from(format!("  {text}  ")).expect("o limite deveria ser aceito");
        assert_eq!(name.as_str(), text);
        assert!(matches!(
            TaskName::try_from(format!("{text}á")),
            Err(TaskNameError::TooLong)
        ));
    }
}
