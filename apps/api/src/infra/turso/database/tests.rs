use super::*;
use std::time::Duration;
use std::time::Instant;
use turso::transaction::TransactionBehavior;

#[tokio::test]
async fn waiting_write_succeeds_when_other_transaction_releases_lock() {
    let database = open_database(":memory:")
        .await
        .expect("o banco deveria abrir");
    let mut first = connect(database.raw())
        .await
        .expect("a conexão deveria abrir");
    let second = connect(database.raw())
        .await
        .expect("a conexão deveria abrir");
    let transaction = first
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .expect("a primeira conexão deveria obter o bloqueio de escrita");

    let write = second.execute(
        "INSERT INTO lists (id, name) VALUES ('list-id', 'Escola')",
        (),
    );
    let release = async {
        tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(50)))
            .await
            .expect("a espera de teste deveria terminar");
        transaction
            .commit()
            .await
            .expect("a primeira transação deveria liberar o bloqueio");
    };

    let (result, ()) = tokio::join!(write, release);
    assert_eq!(
        result.expect("a escrita deveria prosseguir após a liberação"),
        1
    );
}

#[tokio::test]
async fn waiting_write_returns_busy_after_timeout() {
    let database = open_database(":memory:")
        .await
        .expect("o banco deveria abrir");
    let mut first = connect(database.raw())
        .await
        .expect("a conexão deveria abrir");
    let second = connect(database.raw())
        .await
        .expect("a conexão deveria abrir");
    let transaction = first
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .expect("a primeira conexão deveria obter o bloqueio de escrita");

    let started = Instant::now();
    let result = second
        .execute(
            "INSERT INTO lists (id, name) VALUES ('list-id', 'Escola')",
            (),
        )
        .await;

    assert!(matches!(result, Err(turso::Error::Busy(_))));
    assert!(started.elapsed() >= BUSY_TIMEOUT);
    transaction
        .rollback()
        .await
        .expect("a transação de teste deveria ser desfeita");
}
