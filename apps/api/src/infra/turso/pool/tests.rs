use std::time::Duration;

use super::*;

async fn pool(size: usize) -> DatabasePool {
    let database = turso::Builder::new_local(":memory:")
        .build()
        .await
        .expect("o banco deveria abrir");
    DatabasePool::with_limits(database, size, Duration::from_millis(25))
        .expect("o pool deveria ser configurado")
}

async fn count_entries(pool: &DatabasePool) -> i64 {
    let connection = pool.get().await.expect("a conexão deveria ser emprestada");
    let mut rows = connection
        .query("SELECT COUNT(*) FROM entries", ())
        .await
        .expect("a contagem deveria funcionar");
    rows.next()
        .await
        .expect("a leitura deveria funcionar")
        .expect("a contagem deveria existir")
        .get(0)
        .expect("a contagem deveria ser inteira")
}

mod capacity;
mod recovery;
mod reuse;
