# Mapa do código

[Índice da documentação](README.md)

## Monorepo e pacote Rust

```text
todo-rust/
├── package.json              # comandos pnpm executados pela raiz
├── pnpm-workspace.yaml       # inclui os pacotes de apps/*
└── apps/api/
    ├── Cargo.toml            # pacote todo-api e suas dependências
    ├── Cargo.lock            # versões resolvidas pelo Cargo
    ├── package.json          # pacote pnpm api; encaminha comandos ao Cargo/Node
    ├── .env.example          # exemplo de configuração local
    ├── README.md             # operação, ambiente e limites
    ├── docs/                 # capítulos e guias de consulta
    ├── src/                  # código Rust da aplicação
    ├── tests/                # testes de integração que executam o binário
    ├── scripts/benchmark/    # scripts Node do benchmark
    └── target/               # compilação, ferramentas e resultados gerados
```

O backend é uma crate binária com entrada em `src/main.rs`. Pnpm não compila o
Rust: os scripts do pacote `api` executam Cargo no diretório correto. A raiz do
monorepo não é um workspace Cargo e não precisa de um `Cargo.toml` próprio.

`.env`, bancos locais e `target/` são ignorados pelo Git. `.env.example`, arquivos
SQL de migrations, código e documentação fazem parte do projeto.

## Composição e configuração

| Arquivo | O que encontrar |
| --- | --- |
| [main.rs](../src/main.rs) | Chamada de startup, impressão das falhas e código de saída do processo. |
| [startup.rs](../src/startup.rs) | Sequência de inicialização e execução; não contém handlers de CRUD. |
| [startup/error.rs](../src/startup/error.rs) | `StartupError`, contexto das falhas e apresentação da cadeia de causas. |
| [config.rs](../src/config.rs) | Composição de `AppConfig` a partir das entradas. |
| [config/environment.rs](../src/config/environment.rs) | Única leitura das cinco variáveis do processo com `std::env`. |
| [config/dotenv.rs](../src/config/dotenv.rs) | Carregamento opcional do arquivo `.env`. |
| [config/server.rs](../src/config/server.rs) | Endereço, limite TCP e prazos de cabeçalhos e encerramento. |
| [config/http.rs](../src/config/http.rs) | Configuração HTTP, tamanho/prazo do corpo e limite de requisições. |
| [config/database.rs](../src/config/database.rs) | Caminho do banco, limite do pool e prazos de banco e pool. |
| [config/logging.rs](../src/config/logging.rs) | Construção e validação de `EnvFilter`. |
| [config/error.rs](../src/config/error.rs) | Erros de configuração com identificação da entrada problemática. |
| [app.rs](../src/app.rs) | União dos routers das features, OpenAPI, fallbacks e ordem dos middlewares. |
| [app_state.rs](../src/app_state.rs) | `AppState`, compartilhando `ListServices` e `TaskServices` com `Arc`. |

`src/app.rs` é a composição do servidor. Já a pasta `app/` dentro de uma feature
é a camada de casos de uso daquela feature. São responsabilidades diferentes.

## Estrutura de uma feature

```text
src/features/<feature>/
├── mod.rs
├── domain/
│   ├── mod.rs
│   ├── <entidade>.rs
│   └── <newtype>.rs
├── app/
│   ├── mod.rs
│   ├── interfaces/
│   │   └── <feature>_repository.rs
│   └── usecases/
│       └── <operacao>.rs
└── infra/
    ├── mod.rs
    ├── services.rs
    ├── http/
    │   ├── routes.rs
    │   ├── error.rs
    │   ├── <feature>_response.rs
    │   └── <operacao>.rs
    └── turso/
        ├── turso_<feature>_repository.rs
        ├── <feature>_row.rs
        ├── error.rs
        ├── <operacao_sql>.rs
        ├── tests.rs
        └── tests/
```

| Camada | Responsabilidade | Evitar colocar aqui |
| --- | --- | --- |
| `domain` | Entidades, tipos válidos e regras de seus valores. | Status HTTP, queries e pool. |
| `app/interfaces` | Contratos exigidos pelos casos de uso e resultados de persistência. | Implementações Turso ou detalhes do Axum. |
| `app/usecases` | Decisões da operação, usando o contrato do repositório. | Parsing de JSON e montagem de respostas HTTP. |
| `infra/http` | Entrada/saída HTTP, conversão em comando, handler, erros e OpenAPI. | SQL ou cópia das regras de domínio. |
| `infra/turso` | SQL, reconstrução de entidades e tradução dos erros do driver/pool. | Decidir o formato JSON de um erro. |
| `infra/services.rs` | Instanciar casos de uso com os repositórios concretos. | Regras de negócio. |

As dependências apontam para dentro: o adaptador implementa o contrato de `app`;
o caso de uso trabalha com esse contrato e com o domínio. A montagem concreta
fica em `infra/services.rs`. O parâmetro genérico `R: ListRepository` ou
`R: TaskRepository` permite usar o adaptador real ou um repositório de teste.

## Correspondência entre listas e tarefas

| Responsabilidade | Feature `list` | Feature `task` |
| --- | --- | --- |
| Entidade | `domain/list.rs` | `domain/task.rs` |
| ID e nome | `domain/list_id.rs`, `list_name.rs` | `domain/task_id.rs`, `task_name.rs` |
| Descrição | Não existe | `domain/task_description.rs` |
| Contrato | `app/interfaces/list_repository.rs` | `app/interfaces/task_repository.rs` |
| Criar | `app/usecases/create_list.rs` | `app/usecases/create_task.rs` |
| Listar | `app/usecases/list_lists.rs` | `app/usecases/list_tasks.rs` |
| Buscar por ID | `app/usecases/get_list.rs` | Não há operação de busca individual de tarefa. |
| Atualizar/excluir | `update_list.rs`, `delete_list.rs` nos use cases | `update_task.rs`, `delete_task.rs` nos use cases |
| Resposta HTTP | `infra/http/list_response.rs` | `infra/http/task_response.rs` |
| Adaptador | `infra/turso/turso_list_repository.rs` | `infra/turso/turso_task_repository.rs` |
| Reconstrução | `infra/turso/list_row.rs` | `infra/turso/task_row.rs` |
| SQL de criação | `infra/turso/save_list.rs` | `infra/turso/save_task.rs` |
| SQL de listagem | `infra/turso/find_lists.rs` | `infra/turso/find_tasks_by_list.rs` |
| SQL de busca individual | `infra/turso/find_list.rs` | Não existe |

Os arquivos de atualização e exclusão também ficam separados no adaptador. O
arquivo `turso_*_repository.rs` implementa o trait e delega cada operação ao
arquivo de SQL correspondente. Assim, a organização se repete sem concentrar
todas as consultas num arquivo grande.

A rota `/lists/{id}/tasks` pertence ao router da feature `task`, embora sua URL
comece com `/lists`. Procure pelo recurso retornado e pelo caso de uso, não apenas
pelo primeiro segmento da URL.

## Infraestrutura HTTP compartilhada

| Arquivo ou pasta em `src/infra/http/` | Responsabilidade |
| --- | --- |
| `json.rs` | `ApiJson` e `IntoCommand`: JSON seguido da conversão para tipos validados. |
| `path.rs` | `ApiPath`: parsing do ID do caminho pelo `FromStr` do newtype. |
| `pagination.rs` | Entrada `limit`/`offset` e conversão de `Page<T>` para resposta HTTP. |
| `error.rs` | Enum `ApiError`, usado pelos extractors e handlers. |
| `error/rejections.rs` | Conversões de rejeições do Axum e detecção de timeout na cadeia de causas. |
| `error/response.rs` | Status, código público, mensagem, JSON e logs dos erros. |
| `fallback.rs` | Respostas padronizadas para rota desconhecida e método não permitido. |
| `cors.rs` | Parsing das origens e construção de `CorsLayer`. |
| `hosts.rs` e `hosts/` | Configuração da allowlist, parsing e validação de Host/authority. |
| `concurrency.rs` | As 32 vagas de requisições, compartilhadas por um semáforo. |
| `trace.rs` | Span de requisição, padrão de rota, status e duração. |
| `server.rs` | Configuração do servidor, início do encerramento e prazo máximo para terminar. |
| `server/connections.rs` | Limite TCP e wrapper que mantém a permissão durante a vida do socket. |
| `server/error.rs` | Erros do servidor, incluindo esgotamento do prazo de shutdown. |

`src/infra/telemetry.rs` configura o subscriber; `src/infra/shutdown.rs` recebe
os sinais. Esses arquivos são infraestrutura de processo, não handlers HTTP.

## Banco e tipos compartilhados

| Caminho | Responsabilidade |
| --- | --- |
| `src/infra/turso/database.rs` | Abre o banco, constrói o pool e aplica migrations. |
| `src/infra/turso/pool/` | Configuração, manager, empréstimo e recuperação das conexões. |
| `src/infra/turso/migrations.rs` | Registro ordenado e execução transacional das migrations. |
| `src/infra/turso/migrations/history.rs` | Verificação do histórico aplicado. |
| `src/infra/turso/migrations/error.rs` | Erros de aplicação e de histórico. |
| `src/infra/turso/migrations/*.sql` | Evolução do esquema e dos índices. |
| `src/shared/pagination.rs` | `Pagination`, `Page<T>` e validação independente do transporte e do banco. |

O [guia de persistência](persistence.md) detalha esses mecanismos. O mapa dos
testes e dos scripts fica em [Executar e manter](development.md).

## Convenções de módulos Rust

Um arquivo como `error.rs` pode declarar submódulos que ficam em `error/`.
Por exemplo, `infra/http/error.rs` declara `response` e `rejections`, cujos
arquivos estão na pasta vizinha. `mod.rs` declara o conteúdo de um módulo
representado por diretório. A árvore física precisa acompanhar as declarações
`mod`, não basta criar um arquivo para ele ser compilado.

`pub(crate)` permite uso dentro desta crate. Não representa uma rota pública nem
permissão de acesso de um usuário. `#[cfg(test)]` inclui helpers apenas na
compilação de testes; testes locais ficam no final do arquivo ou em submódulos
`tests`, sem misturar implementação e fixtures.
