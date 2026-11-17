use turso::Row;

use crate::features::{
    list::domain::list_id::ListId,
    task::{
        app::interfaces::task_repository::TaskRepositoryError,
        domain::{
            task::Task, task_description::TaskDescription, task_id::TaskId, task_name::TaskName,
        },
    },
};

pub(super) fn task_from_row(row: &Row) -> Result<Task, TaskRepositoryError> {
    let id: String = row.get(0)?;
    let list_id: String = row.get(1)?;
    let name: String = row.get(2)?;

    let id: TaskId = id
        .parse()
        .map_err(|error| TaskRepositoryError::Persistence(Box::new(error)))?;
    let list_id: ListId = list_id
        .parse()
        .map_err(|error| TaskRepositoryError::Persistence(Box::new(error)))?;
    let name = TaskName::try_from(name)
        .map_err(|error| TaskRepositoryError::Persistence(Box::new(error)))?;
    let description: Option<String> = row.get(3)?;
    let description = match description {
        Some(text) => {
            let description = TaskDescription::try_from(text)
                .map_err(|error| TaskRepositoryError::Persistence(Box::new(error)))?;

            Some(description)
        }
        None => None,
    };

    Ok(Task {
        id,
        list_id,
        name,
        description,
    })
}
