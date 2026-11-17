use crate::features::list::app::interfaces::list_repository::ListRepositoryError;
use crate::infra::turso::pool::PoolError;

impl From<PoolError> for ListRepositoryError {
    fn from(error: PoolError) -> Self {
        match error {
            PoolError::Backend(error) => Self::from(error),
            error @ (PoolError::Timeout(_) | PoolError::Closed) => Self::Busy(Box::new(error)),
            error => Self::Persistence(Box::new(error)),
        }
    }
}

impl From<turso::Error> for ListRepositoryError {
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
