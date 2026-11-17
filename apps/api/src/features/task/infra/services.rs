use crate::infra::turso::pool::DatabasePool;

use crate::features::task::app::usecases::{
    create_task::CreateTask, delete_task::DeleteTask, list_tasks::ListTasks,
    update_task::UpdateTask,
};

use super::turso::turso_task_repository::TursoTaskRepository;

pub(crate) struct TaskServices {
    pub(crate) create: CreateTask<TursoTaskRepository>,
    pub(crate) list: ListTasks<TursoTaskRepository>,
    pub(crate) update: UpdateTask<TursoTaskRepository>,
    pub(crate) delete: DeleteTask<TursoTaskRepository>,
}

impl TaskServices {
    pub(crate) fn new(pool: DatabasePool) -> Self {
        let repository = || TursoTaskRepository::new(pool.clone());

        Self {
            create: CreateTask::new(repository()),
            list: ListTasks::new(repository()),
            update: UpdateTask::new(repository()),
            delete: DeleteTask::new(repository()),
        }
    }
}
