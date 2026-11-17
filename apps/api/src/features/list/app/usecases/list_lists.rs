use crate::features::list::{
    app::interfaces::list_repository::{ListRepository, ListRepositoryError},
    domain::list::List,
};
use crate::shared::pagination::{Page, Pagination};

pub struct ListLists<R> {
    repository: R,
}

impl<R: ListRepository> ListLists<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, pagination: Pagination) -> Result<Page<List>, ListRepositoryError> {
        Ok(Page::from_fetched(
            self.repository.find_all(pagination).await?,
            pagination,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_repository::InMemoryListRepository;
    use super::*;
    use crate::features::list::domain::{list_id::ListId, list_name::ListName};

    #[tokio::test]
    async fn returns_saved_lists() {
        let repository = InMemoryListRepository::default();
        let usecase = ListLists::new(repository);
        let list = List {
            id: ListId::new(),
            name: ListName::try_from("Escola".to_string())
                .expect("o nome de teste deveria ser válido"),
        };
        usecase
            .repository
            .save(&list)
            .await
            .expect("a preparação deveria salvar a lista");
        let lists = usecase
            .execute(Default::default())
            .await
            .expect("a listagem deveria funcionar");
        assert_eq!(lists.items.len(), 1);
        assert_eq!(lists.items[0].id, list.id);
    }
    #[tokio::test]
    async fn returns_empty_when_no_lists_exist() {
        let usecase = ListLists::new(InMemoryListRepository::default());
        assert!(
            usecase
                .execute(Default::default())
                .await
                .expect("a consulta do repositório vazio deveria funcionar")
                .items
                .is_empty()
        );
    }
}
