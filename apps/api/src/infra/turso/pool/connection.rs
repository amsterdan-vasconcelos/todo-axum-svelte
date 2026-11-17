use std::ops::{Deref, DerefMut};

use deadpool::managed::Object;
use turso::Connection;

use super::manager::ConnectionManager;

#[derive(Debug)]
// O empréstimo deve durar até descartar todos os Rows e Statements da operação.
// Clonar a conexão interna permitiria usá-la depois de devolver a vaga ao pool.
pub(crate) struct PooledConnection {
    inner: Option<Object<ConnectionManager>>,
}

impl PooledConnection {
    pub(super) fn new(connection: Object<ConnectionManager>) -> Self {
        Self {
            inner: Some(connection),
        }
    }
}

impl Deref for PooledConnection {
    type Target = Connection;

    fn deref(&self) -> &Self::Target {
        self.inner
            .as_deref()
            .expect("a conexão emprestada deveria existir")
    }
}

impl DerefMut for PooledConnection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inner
            .as_deref_mut()
            .expect("a conexão emprestada deveria existir")
    }
}

impl Drop for PooledConnection {
    fn drop(&mut self) {
        // Uma operação cancelada ou com erro pode deixar uma transação aberta.
        // Descartamos a conexão imediatamente para não manter seu bloqueio no
        // banco enquanto ela aguarda o próximo empréstimo dentro do pool.
        let reusable = !std::thread::panicking() && matches!(self.is_autocommit(), Ok(true));
        if !reusable && let Some(connection) = self.inner.take() {
            drop(Object::take(connection));
        }
    }
}
