# Executar, testar e manter

[Índice da documentação](README.md)

## Primeira execução

Tenha Rust/Cargo, rustfmt, Clippy, Node.js e pnpm disponíveis. O campo
`packageManager` do [package.json da raiz](../../../package.json) registra a
versão de pnpm adotada. Os comandos deste guia partem da raiz do monorepo.

```sh
pnpm install
cp apps/api/.env.example apps/api/.env
pnpm dev:api
```

Copie o exemplo apenas se ainda não tiver um `.env` local, para preservar suas
configurações. O arquivo é opcional: sem ele e sem variáveis no ambiente, a API
usa `127.0.0.1:8000` e `todo.db`. As migrations rodam automaticamente ao iniciar.
Pnpm executa o pacote no diretório `apps/api`; portanto o banco padrão fica ali.

Em outro terminal:

```sh
curl http://127.0.0.1:8000/health
curl http://127.0.0.1:8000/openapi.json
```

`pnpm dev:api` executa `cargo run`; não instala um observador de arquivos e não
reinicia automaticamente após editar Rust. Pare com `Ctrl+C` e execute novamente.
O script raiz `pnpm dev` usa o paralelismo do pnpm para os pacotes em `apps/*`;
atualmente há apenas a API.

## Comandos pela raiz

| Comando | O que faz |
| --- | --- |
| `pnpm dev:api` | Compila e executa a API em desenvolvimento. |
| `pnpm check:api` | Verifica o Rust com `cargo check`, sem iniciar servidor. |
| `pnpm test:api` | Executa os testes Rust. |
| `pnpm add:api <crate>` | Encaminha a adição de dependência ao `cargo add`. |
| `pnpm format:api` | Aplica rustfmt. |
| `pnpm format:check:api` | Confere formatação sem alterar arquivos. |
| `pnpm lint:api` | Executa Clippy com `--all-targets -- -D warnings`. |
| `pnpm verify:api` | Formatação, Clippy, testes Rust e testes Node dos benchmarks, nessa ordem. |
| `pnpm build:api` | Compila `todo-api` com `--release --locked`. |
| `pnpm start:api` | Compila se necessário e executa em release, com lockfile. |
| `pnpm bench:setup:api` | Prepara a versão fixada de `oha` para carga HTTP. |
| `pnpm bench:api` | Executa as medições HTTP em release. |
| `pnpm bench:db:api` | Executa as medições isoladas do banco em release. |
| `pnpm test:bench:api` | Testa os scripts Node, sem executar a carga. |

O `verify:api` para na primeira falha e não reformata o código. Para Cargo sem
um alias pnpm, indique o manifesto em vez de mudar de diretório:

```sh
cargo check --manifest-path apps/api/Cargo.toml
cargo test --manifest-path apps/api/Cargo.toml updates
```

`--manifest-path` aponta para a crate. Não torna o diretório de execução igual
ao diretório do manifesto; isso importa ao executar um binário que lê `.env`
e caminhos relativos. Para iniciar com a configuração local habitual, prefira
os scripts pnpm do pacote.

## Configuração e diagnóstico

A referência de todas as variáveis, exemplos, hosts, CORS e prazos está no
[README operacional](../README.md). As cinco entradas são `API_BIND_ADDRESS`,
`DATABASE_PATH`, `API_ALLOWED_HOSTS`, `CORS_ALLOWED_ORIGINS` e `RUST_LOG`.

- Variável ausente usa o padrão. Um valor definido, mas inválido, impede iniciar.
- Variáveis do processo têm prioridade sobre `.env`.
- `.env` é procurado no diretório de execução, sem busca pelos diretórios pais.
- O diretório pai do arquivo de banco deve existir.
- Falhas de inicialização exibem contexto e causas em stderr e saem com código `1`.

Se a porta estiver ocupada, pare o outro processo ou configure outro endereço.
Se receber `403 host_not_allowed`, confira `API_ALLOWED_HOSTS`; mudar CORS não
resolve esse erro. Se o navegador bloquear uma resposta, confira a origem em
`CORS_ALLOWED_ORIGINS`. Para `503`, o campo `code` distingue sobrecarga HTTP de
indisponibilidade do banco; use os logs para investigar a causa preservada.

Os limites de conexões, requisições, corpo, prazos e pool são constantes nos
módulos `config/server.rs`, `config/http.rs` e `config/database.rs`. Não há uma
variável de ambiente para cada constante. Alterá-las exige recompilar e revisar
os testes e os textos OpenAPI que descrevem os valores.

## Onde ficam os testes

| Local, a partir de `apps/api` | O que verifica |
| --- | --- |
| `src/features/*/domain/*.rs`, módulos `tests` | Newtypes, limites e normalização. |
| `src/features/list/app/usecases/*.rs`, módulos `tests` | Casos de uso de lista com repositório em memória. |
| `src/features/*/infra/turso/tests/` | SQL real, reconstrução, exclusões, atualizações e planos de consulta. |
| `src/infra/turso/migrations/tests/` | Histórico, índices e rollback das migrations. |
| `src/infra/turso/pool/tests/` | Capacidade, reutilização, cancelamento e recuperação de conexões. |
| `src/app/tests/` | Router com banco real, sem abrir servidor TCP; CRUD, validação, OpenAPI e middlewares. |
| `src/config/tests/` e módulos HTTP locais | Parsing de configurações e detalhes dos componentes. |
| `tests/` | Binário em processo separado: startup, TCP, cabeçalhos, hosts e shutdown. |
| `scripts/benchmark/tests/` | Parsing de opções e cálculo de métricas dos scripts Node. |

Os testes do Router se dividem por assunto: `lists`, `tasks`, `pagination`,
`hosts`, `limits`, `cors`, `concurrency`, `deadlines`, `request_validation`,
`request_logs`, `availability` e `fallbacks`. Dentro dos assuntos maiores,
subarquivos separam criação, listagem, atualização, exclusão e schemas.

Os helpers ficam em `support.rs` ou `support/`. O fake de listas está em
`app/usecases/test_repository.rs`, habilitado somente em testes, e usa
`Mutex<Vec<List>>`. O banco de produção não usa esse fake. As verificações de
tarefas estão principalmente nos testes do adaptador e do Router.

Os testes de processo usam `tempfile::TempDir` e bancos isolados. Nos testes
Unix, `nix` envia sinais tipados ao processo filho. Mantenha o diretório vivo
até encerrar o processo e fechar os recursos. Testes de configuração podem
fornecer valores explicitamente; evite alterar o ambiente global de um processo
com testes concorrentes.

## Medir desempenho

Use os [benchmarks HTTP](performance.md) e os
[benchmarks do banco](database-performance.md). Os scripts preparam bancos e
portas temporários para evitar medir sobre os dados do uso cotidiano.

`target/bench-tools` contém a ferramenta de carga local; `target/bench-results`
guarda resultados e metadados. São artefatos gerados, ignorados pelo Git e
removidos por `cargo clean`. A medição interna do banco é um teste Rust ignorado
na execução normal e acionado pelo script específico.

Compare release com release, usando os mesmos dados, concorrência e nível de
logs. As medições com `info` e `warn` não justificaram adicionar outra thread
de escrita de logs; a implementação mantém stderr síncrono. Não trate uma
execução local como garantia de capacidade em outro computador ou banco remoto.

## Como adicionar ou alterar uma operação

Siga a direção `domain -> app -> infra`:

1. **Domínio:** defina a entidade ou regra em um newtype; mantenha Axum e SQL fora.
2. **Contrato:** ajuste `app/interfaces/*_repository.rs` com os tipos necessários.
   Distinga ausência de recurso de falha com `Option`, resultado específico ou
   booleano, conforme a operação existente equivalente.
3. **Caso de uso:** implemente a coordenação em `app/usecases/`, com `execute`
   associado ao tipo do caso de uso e dependência do trait do repositório.
4. **Persistência:** crie a operação SQL em arquivo próprio de `infra/turso/`,
   delegue pelo adaptador e use os conversores de linhas e erros da feature.
   Se necessário, acrescente uma migration sem editar o histórico anterior.
5. **HTTP:** defina request, conversão `IntoCommand`, handler e resposta. Use
   `ApiJson`, `ApiPath` e paginação compartilhados para as entradas equivalentes.
6. **Composição:** monte o caso de uso em `infra/services.rs` e registre o handler
   no `infra/http/routes.rs` da feature. Uma nova feature também precisa ser
   declarada em `features/mod.rs` e unida em `AppState` e `app.rs`.
7. **Contrato e verificações:** documente a operação com utoipa, acrescente testes
   relevantes de regra, SQL e HTTP/OpenAPI e rode `pnpm verify:api`.
8. **Documentação:** atualize regras, rotas, mapa e configuração afetados.

Antes de criar uma abstração compartilhada, procure uma operação equivalente na
outra feature. Prefira a mesma localização e convenção para responsabilidades
equivalentes. Extraia código comum quando ele representar a mesma regra; não
una arquivos apenas porque algumas linhas se parecem.

Os testes ficam no final dos arquivos ou em submódulos `tests`. Mantenha fixtures
e helpers separados da implementação principal. O
[mapa do código](code-map.md) ajuda a encontrar o lugar de cada mudança.
