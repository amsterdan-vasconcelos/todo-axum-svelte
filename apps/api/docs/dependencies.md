# Bibliotecas e ferramentas

[Índice da documentação](README.md)

Esta página descreve as dependências diretas de [Cargo.toml](../Cargo.toml), não
todas as dependências transitivas. A coluna de versão mostra a declaração no
manifesto; [Cargo.lock](../Cargo.lock) registra as versões efetivamente resolvidas.
Não interprete esses números como indicação da última versão publicada.

## HTTP e execução

| Crate | Declaração | Onde é usada | Papel no projeto |
| --- | --- | --- | --- |
| `axum` | `0.8.9` | `src/app.rs`, handlers e `src/infra/http/` | Router, extractors, estado, JSON, respostas e integração de middleware. |
| `axum-server` | `0.9.2` | `src/infra/http/server.rs` e `server/connections.rs` | Servidor HTTP/1, configuração do prazo de cabeçalhos, acceptor e controle de encerramento. |
| `tokio` | `1.54.1` | `src/startup.rs`, servidor, sinais, concorrência e testes | Runtime assíncrono, TCP, temporizadores, semáforos e sinais do sistema. |
| `tower` | `0.5.3` | `src/app.rs` e testes do Router | `ServiceBuilder` para compor camadas e `ServiceExt::oneshot` nos testes sem servidor TCP. |
| `tower-http` | `0.7.1` | `src/infra/http/cors.rs`, `trace.rs` e `src/app.rs` | CORS, tracing HTTP e prazo para receber o corpo da requisição. |

O limite de 32 requisições é implementado em `infra/http/concurrency.rs`, usando
um semáforo do Tokio. O limite de 64 conexões TCP usa o acceptor do axum-server
com uma permissão que acompanha o socket. Não utilizamos um middleware Tower de
concorrência nem um rate limiter por minuto.

Tokio habilita `macros`, `rt-multi-thread`, `net`, `signal`, `time` e `sync`.
Tower habilita `util`; Tower HTTP habilita `cors`, `timeout` e `trace`. Os recursos
declarados no manifesto fazem parte da configuração de compilação.

## Persistência e domínio

| Crate | Declaração | Onde é usada | Papel no projeto |
| --- | --- | --- | --- |
| `turso` | `0.8.3` | `src/infra/turso/` e adaptadores de cada feature | Abre o banco local, cria conexões, executa SQL e oferece transações e leitura de linhas. |
| `deadpool` | `0.13.1` | `src/infra/turso/pool/` | Gerencia o conjunto limitado de conexões e os empréstimos assíncronos. |
| `uuid` | `1.29.2` | `ListId`, `TaskId`, fixtures e testes | Gera UUID v4 e interpreta/formata identificadores. |
| `thiserror` | `2.0.21` | Domínio, contratos de repositório, configuração, migrations e startup | Deriva implementações de erro e declara mensagens, conversões e causas. |

Deadpool usa apenas os recursos `managed` e `rt_tokio_1`, sem os recursos padrão.
Seu `Manager` conhece o Turso; os casos de uso não conhecem Deadpool. O driver
configura cada conexão e o pool controla sua quantidade e reutilização.

`thiserror` não decide status HTTP. Essa tradução pertence a `infra/http/error.rs`
de cada feature e ao erro HTTP compartilhado. `#[from]` permite conversões usadas
por `?`; `#[source]` preserva a causa para diagnóstico.

O domínio pode usar `uuid` e `thiserror`; sua independência significa não depender
de Axum, Turso, Deadpool ou dos adaptadores concretos, e não ausência de toda crate.

## Dados, configuração e observabilidade

| Crate | Declaração | Onde é usada | Papel no projeto |
| --- | --- | --- | --- |
| `serde` | `1.0.229` | Requests, responses, paginação e resultado do benchmark | `Deserialize` para entrada e `Serialize` para saída. Rejeita campos desconhecidos nos DTOs de entrada. |
| `dotenvy` | `0.15.7` | `src/config/dotenv.rs` | Carrega o `.env` opcional do diretório de execução antes do runtime. |
| `url` | `2.5.8` | `src/infra/http/cors.rs` e `hosts/authority.rs` | Interpreta e normaliza origens e nomes de host. |
| `tracing` | `0.1.44` | Startup, servidor, erros, migrations e middleware de trace | Registra eventos e spans com contexto da requisição. |
| `tracing-subscriber` | `0.3.23` | `src/config/logging.rs` e `src/infra/telemetry.rs` | Interpreta o `EnvFilter` e configura a formatação e escrita em stderr. |

Ler variáveis do processo é responsabilidade de `std::env` em
`config/environment.rs`. Dotenvy carrega o arquivo; ela não substitui a validação
dos valores. Serde não substitui `TryFrom` dos newtypes nem as regras de negócio.

Os logs usam escrita síncrona em stderr. Não há `tracing-appender` nem thread
dedicada aos logs na implementação atual.

## OpenAPI

| Crate | Declaração | Onde é usada | Papel no projeto |
| --- | --- | --- | --- |
| `utoipa` | `6` | DTOs, paginação e atributos dos handlers | Schemas, parâmetros, operações e respostas documentadas. |
| `utoipa-axum` | `0.3` | `infra/http/routes.rs` de cada feature e `src/app.rs` | Compõe os routers juntamente com suas operações OpenAPI. |

`ToSchema` descreve os DTOs, `IntoParams` descreve a paginação e `#[utoipa::path]`
descreve cada operação. `OpenApiRouter` une esses dados; `split_for_parts()` entrega
o Router e o documento servido em `/openapi.json`.

Os atributos de schema documentam os limites, mas não executam a validação de
domínio. Documentar um `404` também não implementa o caminho que o retorna.
Os testes verificam partes relevantes do contrato.

## Dependências de desenvolvimento

| Crate/recurso | Declaração | Uso |
| --- | --- | --- |
| `futures-util` | `0.3` | Streams de corpos parciais e cenários assíncronos de prazo e concorrência nos testes. |
| `serde_json` | `1.0.154` | Construção e inspeção de JSON nos testes e geração dos resultados do benchmark interno. |
| `tempfile` | `3.27.0` | `TempDir` nos testes de processo e na fixture do benchmark do banco; remove gerenciamento manual de diretórios. |
| `tokio/test-util` | `1.54.1` | Controle de tempo e recursos de teste do runtime. |
| `nix` | `0.31.3` | Envio tipado de `SIGINT` e `SIGTERM` nos testes Unix. Habilita `signal`, sem recursos padrão. |

Nix está na seção de dependências de desenvolvimento de `cfg(unix)`. Tempfile
deve permanecer vivo enquanto o banco ou processo usa seu diretório. A fixture
descarta primeiro o banco e depois o `TempDir`.

## Ferramentas externas às crates da API

| Ferramenta | Responsabilidade |
| --- | --- |
| Cargo | Compilar, executar, testar e gerenciar dependências Rust. |
| rustfmt e Clippy | Formatação e análise estática. |
| pnpm | Coordenar os pacotes e oferecer comandos pela raiz do monorepo. |
| Node.js | Executar os scripts `.mjs` de preparação, carga e relatórios. |
| `oha` | Gerar carga HTTP e produzir estatísticas; instalado pelo setup do benchmark em `target/bench-tools`. |

Não utilizamos Criterion, ORM ou framework adicional de validação. O benchmark
interno possui seu próprio conjunto de medições; os detalhes estão no
[guia de custos do banco](database-performance.md). Orval será utilizado pelo
frontend; não é uma dependência Rust do backend.
