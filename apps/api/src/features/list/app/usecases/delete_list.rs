use crate::features::list::{
    app::interfaces::list_repository::{ListRepository, ListRepositoryError},
    domain::list_id::ListId,
};

pub struct DeleteList<R> {
    repository: R,
}

impl<R: ListRepository> DeleteList<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: ListId) -> Result<bool, ListRepositoryError> {
        self.repository.delete(id).await
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_repository::InMemoryListRepository;
    use super::*;
    use crate::features::list::domain::{list::List, list_name::ListName};

    #[tokio::test]
    async fn deletes_existing_list() {
        let repository = InMemoryListRepository::default();
        let list = List {
            id: ListId::new(),
            name: ListName::try_from("Compras".to_string())
                .expect("o nome de teste deveria ser válido"),
        };
        repository
            .save(&list)
            .await
            .expect("a preparação deveria salvar a lista");
        let usecase = DeleteList::new(repository);
        assert!(
            usecase
                .execute(list.id)
                .await
                .expect("a exclusão deveria funcionar")
        );
        assert!(
            usecase
                .repository
                .find_by_id(list.id)
                .await
                .expect("a consulta após a exclusão deveria funcionar")
                .is_none()
        );
    }
    #[tokio::test]
    async fn returns_false_for_missing_id() {
        let usecase = DeleteList::new(InMemoryListRepository::default());
        assert!(
            !usecase
                .execute(ListId::new())
                .await
                .expect("a exclusão de ID inexistente deveria retornar sem erro")
        );
    }
}
