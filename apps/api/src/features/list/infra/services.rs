use crate::infra::turso::pool::DatabasePool;

use crate::features::list::app::usecases::{
    create_list::CreateList, delete_list::DeleteList, get_list::GetList, list_lists::ListLists,
    update_list::UpdateList,
};

use super::turso::turso_list_repository::TursoListRepository;

pub(crate) struct ListServices {
    pub(crate) create: CreateList<TursoListRepository>,
    pub(crate) get: GetList<TursoListRepository>,
    pub(crate) list: ListLists<TursoListRepository>,
    pub(crate) update: UpdateList<TursoListRepository>,
    pub(crate) delete: DeleteList<TursoListRepository>,
}

impl ListServices {
    pub(crate) fn new(pool: DatabasePool) -> Self {
        let repository = || TursoListRepository::new(pool.clone());

        Self {
            create: CreateList::new(repository()),
            get: GetList::new(repository()),
            list: ListLists::new(repository()),
            update: UpdateList::new(repository()),
            delete: DeleteList::new(repository()),
        }
    }
}
