use crate::features::list::{
    app::interfaces::list_repository::{ListRepository, ListRepositoryError},
    domain::{list::List, list_id::ListId, list_name::ListName},
};

pub struct UpdateList<R> {
    repository: R,
}

impl<R: ListRepository> UpdateList<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: ListId,
        name: ListName,
    ) -> Result<Option<List>, ListRepositoryError> {
        if !self.repository.update_name(id, &name).await? {
            return Ok(None);
        }

        Ok(Some(List { id, name }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_repository::InMemoryListRepository;
    use super::*;

    #[tokio::test]
    async fn updates_existing_list_name() {
        let repository = InMemoryListRepository::default();
        let list = List {
            id: ListId::new(),
            name: ListName::try_from("Compras".to_string())
                .expect("o nome inicial deveria ser válido"),
        };
        repository
            .save(&list)
            .await
            .expect("a preparação deveria salvar a lista");
        let usecase = UpdateList::new(repository);
        let updated = usecase
            .execute(
                list.id,
                ListName::try_from("  Escola  ".to_string())
                    .expect("o novo nome deveria ser válido"),
            )
            .await
            .expect("a atualização deveria funcionar")
            .expect("a lista a atualizar deveria existir");
        assert_eq!(updated.name.as_str(), "Escola");
        let saved = usecase
            .repository
            .find_by_id(list.id)
            .await
            .expect("a consulta da lista atualizada deveria funcionar")
            .expect("a lista atualizada deveria existir");
        assert_eq!(saved.name, updated.name);
    }

    #[tokio::test]
    async fn returns_none_for_missing_id() {
        let usecase = UpdateList::new(InMemoryListRepository::default());
        let name =
            ListName::try_from("Escola".to_string()).expect("o nome de teste deveria ser válido");
        assert!(
            usecase
                .execute(ListId::new(), name)
                .await
                .expect("a atualização de ID inexistente deveria retornar sem erro")
                .is_none()
        );
    }
}
