use crate::features::task::app::interfaces::task_repository::TaskRepositoryError;
use crate::infra::turso::pool::PoolError;

impl From<PoolError> for TaskRepositoryError {
    fn from(error: PoolError) -> Self {
        match error {
            PoolError::Backend(error) => Self::from(error),
            error @ (PoolError::Timeout(_) | PoolError::Closed) => Self::Busy(Box::new(error)),
            error => Self::Persistence(Box::new(error)),
        }
    }
}

impl From<turso::Error> for TaskRepositoryError {
    fn from(error: turso::Error) -> Self {
        match error {
            error @ (turso::Error::Busy(_) | turso::Error::BusySnapshot(_)) => {
                Self::Busy(Box::new(error))
            }
            error @ turso::Error::Constraint(_) => Self::ConstraintViolation(Box::new(error)),
            error => Self::Persistence(Box::new(error)),
        }
    }
}
