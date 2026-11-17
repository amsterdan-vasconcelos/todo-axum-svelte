use std::{path::Path, process::Command};
use tempfile::TempDir;

pub(crate) struct TestDirectory(TempDir);

impl TestDirectory {
    pub(crate) fn new() -> Self {
        let directory = tempfile::Builder::new()
            .prefix("todo-startup-")
            .tempdir()
            .expect("o diretório de teste deveria ser criado");
        Self(directory)
    }

    pub(crate) fn path(&self) -> &Path {
        self.0.path()
    }

    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_todo-api"));
        command.current_dir(self.path());
        for variable in [
            "API_BIND_ADDRESS",
            "API_ALLOWED_HOSTS",
            "DATABASE_PATH",
            "CORS_ALLOWED_ORIGINS",
            "RUST_LOG",
        ] {
            command.env_remove(variable);
        }
        command
    }
}
