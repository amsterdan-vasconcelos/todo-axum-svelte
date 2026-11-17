use crate::features::list::{
    app::interfaces::list_repository::{ListRepository, ListRepositoryError},
    domain::{list::List, list_id::ListId, list_name::ListName},
};

pub struct CreateList<R> {
    repository: R,
}

impl<R: ListRepository> CreateList<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, name: ListName) -> Result<List, ListRepositoryError> {
        let list = List {
            id: ListId::new(),
            name,
        };

        self.repository.save(&list).await?;

        Ok(list)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_repository::InMemoryListRepository;
    use super::*;

    #[tokio::test]
    async fn creates_a_list_with_a_valid_name() {
        let repository = InMemoryListRepository::default();
        let usecase = CreateList::new(repository);

        let list = usecase
            .execute(
                ListName::try_from("  Compras  ".to_string())
                    .expect("o nome de teste deveria ser válido"),
            )
            .await
            .expect("a criação da lista deveria funcionar");

        assert_eq!(list.name.as_str(), "Compras");

        let saved_lists = usecase
            .repository
            .lists
            .lock()
            .expect("a trava do repositório de teste deveria estar disponível");

        assert_eq!(saved_lists.len(), 1);
        assert_eq!(saved_lists[0].id, list.id);
        assert_eq!(saved_lists[0].name, list.name);
    }
}
