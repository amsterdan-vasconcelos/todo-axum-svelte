use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum MigrationError {
    #[error(
        "histórico de migrations inválido: versões aplicadas {applied:?} devem formar um prefixo das versões conhecidas {known:?}"
    )]
    InvalidHistory { applied: Vec<i64>, known: Vec<i64> },

    #[error("não foi possível aplicar a migration {version}")]
    Apply {
        version: i64,
        #[source]
        source: turso::Error,
    },

    #[error("não foi possível acessar o controle de migrations")]
    Database(#[from] turso::Error),
}
