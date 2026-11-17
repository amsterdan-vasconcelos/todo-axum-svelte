use super::*;

async fn create_entries(pool: &DatabasePool) {
    pool.get()
        .await
        .expect("deveria haver vaga")
        .execute("CREATE TABLE entries (id INTEGER PRIMARY KEY)", ())
        .await
        .expect("a tabela deveria ser criada");
}

#[tokio::test]
async fn unfinished_transaction_is_discarded_and_releases_write_lock_immediately() {
    let pool = pool(1).await;
    create_entries(&pool).await;
    let connection = pool.get().await.expect("deveria haver vaga");
    connection
        .execute("BEGIN IMMEDIATE", ())
        .await
        .expect("a transação deveria iniciar");
    connection
        .execute("INSERT INTO entries VALUES (1)", ())
        .await
        .expect("a escrita deveria funcionar");
    drop(connection);
    assert_eq!(pool.inner.status().size, 0);

    // A escrita externa ocorre antes de outro empréstimo: a conexão suja não
    // pode ficar segurando um bloqueio enquanto aguarda reciclagem no pool.
    let external = crate::infra::turso::database::connect(pool.raw())
        .await
        .expect("a conexão externa deveria abrir");
    external
        .execute("INSERT INTO entries VALUES (2)", ())
        .await
        .expect("o bloqueio deveria ter sido liberado");
    assert_eq!(count_entries(&pool).await, 1);
}

#[tokio::test]
async fn cancelling_a_transaction_rolls_back_and_restores_capacity() {
    let pool = pool(1).await;
    create_entries(&pool).await;
    let task_pool = pool.clone();
    let (started, ready) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let mut connection = task_pool.get().await.expect("deveria haver vaga");
        let transaction = connection
            .transaction()
            .await
            .expect("a transação deveria iniciar");
        transaction
            .execute("INSERT INTO entries VALUES (1)", ())
            .await
            .expect("a escrita deveria funcionar");
        started.send(()).expect("o teste deveria aguardar o início");
        std::future::pending::<()>().await;
        drop(transaction);
    });
    ready.await.expect("a transação deveria estar aberta");
    task.abort();
    assert!(
        task.await
            .expect_err("a tarefa deveria ser cancelada")
            .is_cancelled()
    );
    assert_eq!(pool.inner.status().size, 0);
    assert_eq!(count_entries(&pool).await, 0);
    pool.get()
        .await
        .expect("deveria haver vaga após o cancelamento")
        .execute("INSERT INTO entries VALUES (2)", ())
        .await
        .expect("o banco deveria aceitar novas escritas");
}
