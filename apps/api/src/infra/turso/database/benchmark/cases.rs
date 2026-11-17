use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use turso::{Connection, Database};

use crate::{
    config::database::BUSY_TIMEOUT,
    features::{list::infra::turso::LIST_PAGE_SQL, task::infra::turso::TASK_PAGE_SQL},
    infra::turso::database::connect,
    infra::turso::pool::DatabasePool,
};

use super::fixtures::LIST_ID;

#[derive(Clone, Copy)]
pub(super) enum Query {
    Lists,
    Tasks,
}

impl Query {
    fn sql(self) -> &'static str {
        match self {
            Self::Lists => LIST_PAGE_SQL,
            Self::Tasks => TASK_PAGE_SQL,
        }
    }

    fn params(self) -> Vec<turso::Value> {
        match self {
            Self::Lists => vec![turso::Value::Integer(51), turso::Value::Integer(0)],
            Self::Tasks => vec![
                turso::Value::Text(LIST_ID.to_string()),
                turso::Value::Integer(51),
                turso::Value::Integer(0),
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Fresh,
    Reused,
    Cached,
    Pooled,
}

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Timer,
    Create,
    BusyTimeout,
    ForeignKeys,
    Configure,
    Lifecycle,
    PoolCheckout,
    Prepare(Query, Mode),
    CachedMiss(Query),
    Read(Query, Mode),
}

pub(super) const CASES: &[(&str, Operation)] = &[
    ("timer_overhead", Operation::Timer),
    ("connection_create", Operation::Create),
    ("busy_timeout", Operation::BusyTimeout),
    ("foreign_keys", Operation::ForeignKeys),
    ("connection_configured", Operation::Configure),
    ("connection_lifecycle", Operation::Lifecycle),
    ("pool_checkout_return", Operation::PoolCheckout),
    (
        "lists_prepare_fresh",
        Operation::Prepare(Query::Lists, Mode::Fresh),
    ),
    (
        "lists_prepare_reused",
        Operation::Prepare(Query::Lists, Mode::Reused),
    ),
    ("lists_cached_miss", Operation::CachedMiss(Query::Lists)),
    (
        "lists_cached_hit",
        Operation::Prepare(Query::Lists, Mode::Cached),
    ),
    (
        "tasks_prepare_fresh",
        Operation::Prepare(Query::Tasks, Mode::Fresh),
    ),
    (
        "tasks_prepare_reused",
        Operation::Prepare(Query::Tasks, Mode::Reused),
    ),
    ("tasks_cached_miss", Operation::CachedMiss(Query::Tasks)),
    (
        "tasks_cached_hit",
        Operation::Prepare(Query::Tasks, Mode::Cached),
    ),
    (
        "lists_read_fresh",
        Operation::Read(Query::Lists, Mode::Fresh),
    ),
    (
        "lists_read_reused",
        Operation::Read(Query::Lists, Mode::Reused),
    ),
    (
        "lists_read_cached",
        Operation::Read(Query::Lists, Mode::Cached),
    ),
    (
        "lists_read_pooled",
        Operation::Read(Query::Lists, Mode::Pooled),
    ),
    (
        "tasks_read_fresh",
        Operation::Read(Query::Tasks, Mode::Fresh),
    ),
    (
        "tasks_read_reused",
        Operation::Read(Query::Tasks, Mode::Reused),
    ),
    (
        "tasks_read_cached",
        Operation::Read(Query::Tasks, Mode::Cached),
    ),
    (
        "tasks_read_pooled",
        Operation::Read(Query::Tasks, Mode::Pooled),
    ),
];

impl Operation {
    pub fn uses_pool(self) -> bool {
        matches!(self, Self::PoolCheckout | Self::Read(_, Mode::Pooled))
    }

    pub fn reuses_connection(self) -> bool {
        matches!(
            self,
            Self::Prepare(_, Mode::Reused | Mode::Cached)
                | Self::Read(_, Mode::Reused | Mode::Cached)
        )
    }

    pub async fn sample(
        self,
        database: &Database,
        reused: Option<&Connection>,
        pool: Option<&DatabasePool>,
    ) -> Result<Duration, Box<dyn std::error::Error>> {
        let elapsed = match self {
            Self::Timer => Instant::now().elapsed(),
            Self::Create => {
                let started = Instant::now();
                let connection = database.connect()?;
                let elapsed = started.elapsed();
                black_box(&connection);
                drop(connection);
                elapsed
            }
            Self::BusyTimeout => {
                let connection = database.connect()?;
                let started = Instant::now();
                connection.busy_timeout(BUSY_TIMEOUT)?;
                started.elapsed()
            }
            Self::ForeignKeys => {
                let connection = database.connect()?;
                connection.busy_timeout(BUSY_TIMEOUT)?;
                let started = Instant::now();
                connection.execute("PRAGMA foreign_keys = ON", ()).await?;
                started.elapsed()
            }
            Self::Configure | Self::Lifecycle => {
                let started = Instant::now();
                let connection = connect(database).await?;
                if matches!(self, Self::Lifecycle) {
                    drop(connection);
                    started.elapsed()
                } else {
                    let elapsed = started.elapsed();
                    black_box(&connection);
                    drop(connection);
                    elapsed
                }
            }
            Self::PoolCheckout => {
                let pool = pool.expect("o caso deveria ter um pool");
                let started = Instant::now();
                let connection = pool.get().await?;
                drop(connection);
                started.elapsed()
            }
            Self::Prepare(query, mode) => {
                let fresh = if mode == Mode::Fresh {
                    Some(connect(database).await?)
                } else {
                    None
                };
                let connection = fresh
                    .as_ref()
                    .or(reused)
                    .expect("a conexão deveria existir");
                let started = Instant::now();
                let statement = if mode == Mode::Cached {
                    connection.prepare_cached(query.sql()).await?
                } else {
                    connection.prepare(query.sql()).await?
                };
                let elapsed = started.elapsed();
                black_box(&statement);
                drop(statement);
                elapsed
            }
            Self::CachedMiss(query) => {
                let connection = connect(database).await?;
                let started = Instant::now();
                let statement = connection.prepare_cached(query.sql()).await?;
                let elapsed = started.elapsed();
                black_box(&statement);
                drop(statement);
                elapsed
            }
            Self::Read(query, mode) => {
                let params = query.params();
                let started = Instant::now();
                let fresh = if mode == Mode::Fresh {
                    Some(connect(database).await?)
                } else {
                    None
                };
                let pooled = if mode == Mode::Pooled {
                    Some(pool.expect("o caso deveria ter um pool").get().await?)
                } else {
                    None
                };
                let connection = fresh
                    .as_ref()
                    .or(reused)
                    .or(pooled.as_deref())
                    .expect("a conexão deveria existir");
                let mut rows = if mode == Mode::Cached {
                    let mut statement = connection.prepare_cached(query.sql()).await?;
                    statement.query(params).await?
                } else {
                    connection.query(query.sql(), params).await?
                };
                let mut count = 0;
                while let Some(row) = rows.next().await? {
                    black_box(row);
                    count += 1;
                }
                drop(rows);
                drop(fresh);
                drop(pooled);
                let elapsed = started.elapsed();
                assert_eq!(count, 51, "a página deveria conter 51 registros");
                elapsed
            }
        };
        Ok(elapsed)
    }
}
