# Todo Rust

Monorepo de aprendizado com pnpm. A API de listas e tarefas usa Rust, Axum,
utoipa e Turso local, sem usuários ou autenticação. O frontend SvelteKit ainda
será desenvolvido, com shadcn-svelte e cliente gerado por Orval.

## Começar

Pré-requisitos: Rust com Cargo, rustfmt e Clippy; Node.js e pnpm na versão
registrada em `package.json`.

Na raiz do monorepo:

```sh
pnpm install
cp apps/api/.env.example apps/api/.env
pnpm dev:api
```

O `.env` é opcional. A API usa `http://127.0.0.1:8000` por padrão e aplica as
migrations ao iniciar. O diretório pai do banco precisa existir.

```sh
curl http://127.0.0.1:8000/health
curl http://127.0.0.1:8000/openapi.json
pnpm verify:api
```

## Navegação

- [Documentação completa do backend](apps/api/docs/README.md): regras, bibliotecas, mapa do código, fluxo HTTP, persistência e manutenção.
- [Guia de arquitetura e primeira leitura](apps/api/docs/architecture.md)
- [Configuração, comportamento HTTP e scripts da API](apps/api/README.md)
- [Compilação em release e medição de desempenho](apps/api/docs/performance.md)
- [Medição dos custos de conexão e preparação SQL](apps/api/docs/database-performance.md)
- [Exemplo de ambiente](apps/api/.env.example)

`apps/api` contém o projeto Rust e os scripts executados pelo pnpm. Os comandos
`dev:api`, `check:api`, `test:api`, `add:api`, `format:api`, `format:check:api`,
`lint:api`, `verify:api`, `build:api`, `start:api`, `bench:setup:api`, `bench:api`, `bench:db:api`
e `test:bench:api` podem ser executados a partir desta raiz.
