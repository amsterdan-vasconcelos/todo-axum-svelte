use super::*;

#[tokio::test]
async fn clones_share_limit_and_waiting_has_a_deadline() {
    let pool = pool(5).await;
    let mut loans = Vec::new();
    for _ in 0..5 {
        let connection = pool.clone().get().await.expect("deveria haver vaga");
        // A mesma tabela temporária em cada empréstimo exige conexões distintas.
        connection
            .execute("CREATE TEMP TABLE identity (id INTEGER)", ())
            .await
            .expect("cada empréstimo deveria ter sua própria conexão");
        let mut rows = connection
            .query("PRAGMA foreign_keys", ())
            .await
            .expect("o pragma deveria funcionar");
        let enabled: i64 = rows
            .next()
            .await
            .expect("a leitura deveria funcionar")
            .expect("o pragma deveria existir")
            .get(0)
            .expect("o valor deveria ser inteiro");
        assert_eq!(enabled, 1);
        drop(rows);
        loans.push(connection);
    }
    assert!(matches!(
        pool.get().await,
        Err(managed::PoolError::Timeout(managed::TimeoutType::Wait))
    ));
    assert_eq!(pool.inner.status().size, 5);
    drop(loans.pop());
    let _replacement = pool
        .get()
        .await
        .expect("a devolução deveria liberar uma vaga");
}

#[tokio::test]
async fn cancelled_waiter_does_not_lose_capacity() {
    let pool = pool(1).await;
    let connection = pool.get().await.expect("deveria haver vaga");
    assert!(
        tokio::time::timeout(Duration::from_millis(1), pool.get())
            .await
            .is_err()
    );
    drop(connection);
    let _next = pool
        .get()
        .await
        .expect("cancelar a espera não deveria perder a vaga");
    assert_eq!(pool.inner.status().size, 1);
}
