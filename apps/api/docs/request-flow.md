# Fluxo de execução e responsabilidades

[Índice da documentação](README.md)

## Antes de receber uma requisição

[main.rs](../src/main.rs) chama `startup::run()` e converte seu resultado em
código de saída. Startup carrega `.env`, lê e valida a configuração, instala os
logs e cria o runtime Tokio. O carregamento do ambiente ocorre antes das threads.

Dentro do runtime, `open_database()` abre o Turso local, cria o pool e aplica as
migrations pela primeira conexão emprestada. Em seguida, a aplicação monta o
Router, registra os sinais e abre o listener TCP. Falhas interrompem essa sequência
e chegam ao terminal com contexto e cadeia de causas, sem um panic de inicialização.

`AppState` reúne `Arc<ListServices>` e `Arc<TaskServices>`. Os serviços agrupam os
casos de uso já montados com os repositórios Turso. `Arc` permite compartilhar os
mesmos serviços entre requisições; cloná-lo não copia todas as entidades ou abre
um novo banco. Clones de `DatabasePool` também compartilham o mesmo conjunto de vagas.

## Entrada HTTP

```text
conexão TCP
  -> admissão de até 64 sockets
  -> recebimento dos cabeçalhos, com prazo de 10 segundos
  -> roteamento e middlewares
  -> extractors
  -> handler
  -> caso de uso
  -> repositório
  -> resposta
```

No Router, a entrada atravessa:

```text
trace -> hosts -> CORS -> concorrência -> prazo do corpo -> limite de tamanho
      -> extractors -> handler
```

`ServiceBuilder` conserva essa ordem; a resposta percorre o caminho inverso.
Host inválido é rejeitado antes do CORS. Preflight CORS pode terminar antes de
adquirir uma vaga de handler. A permissão de requisição cobre leitura do corpo,
espera pelo pool e execução até produzir a resposta.

O limite de tamanho vale para o JSON completo. O prazo do corpo cobre seu
recebimento, não é um timeout geral para toda consulta SQL. Veja os detalhes
operacionais no [README da API](../README.md).

## Exemplo completo: criar uma tarefa

```mermaid
sequenceDiagram
    participant C as Cliente
    participant E as ApiJson
    participant H as Handler
    participant U as CreateTask
    participant R as TursoTaskRepository
    participant P as DatabasePool
    participant D as Turso
    C->>E: POST /tasks com JSON
    E->>E: Deserialize e IntoCommand
    E->>H: CreateTaskCommand validado
    H->>U: execute(command)
    U->>U: Gera TaskId e monta Task
    U->>R: save(task)
    R->>P: get()
    P-->>R: PooledConnection
    R->>D: INSERT condicionado à existência da lista
    D-->>R: Quantidade de registros inseridos
    R->>R: Devolve a conexão ao sair do escopo
    R-->>U: Created ou ListNotFound
    U-->>H: Task ou erro
    H-->>C: 201 com TaskResponse ou erro JSON
```

### Request, command e entidade

`CreateTaskRequest` é o DTO de transporte: contém `list_id: String`, `name: String`
e `description: Option<String>`, além dos atributos Serde e OpenAPI.

`IntoCommand` converte esse DTO em `CreateTaskCommand`, que contém `ListId`,
`TaskName` e `Option<TaskDescription>`. Aqui o ID é interpretado e os newtypes
validam os textos. A conversão não consulta se a lista existe no banco.

`ApiJson<CreateTaskRequest>` primeiro chama o extractor `Json` do Axum e depois
`into_command()`. Por isso o parâmetro do handler entrega um comando, embora o
parâmetro genérico nomeie o DTO de entrada:

```rust
ApiJson(command): ApiJson<CreateTaskRequest>
```

Quando essa extração falha, o corpo do handler não é executado. O erro já possui
uma conversão para resposta HTTP. Isso mantém validação antes do handler sem
transferir as regras do domínio para uma biblioteca de transporte.

`CreateTask::execute` recebe valores tipados, gera o ID e constrói a entidade.
A gravação decide atomicamente se existe uma lista válida para recebê-la.

### Uma operação equivalente de lista

`CreateListRequest` converte diretamente para `ListName`, porque só esse valor é
necessário. Não existe uma struct `CreateListCommand` apenas para empacotar um
campo. O handler recebe `ApiJson(name)` e chama `state.lists.create.execute(name)`.

### Estado e saída

`State<AppState>` fornece os serviços ao handler. O handler não instancia nem
configura um banco a cada chamada. Ele converte o resultado do caso de uso para
`ListResponse` ou `TaskResponse`, usando `From` e `.into()`.

Os DTOs de saída transformam IDs em texto e consomem os newtypes de texto com
`into_inner()`. Entidades do domínio não precisam implementar Serde nem conhecer
o JSON público. Criação retorna `(StatusCode::CREATED, Json(response))`.

## Caminho de uma listagem

`ApiPagination` extrai `PaginationQuery`, rejeita parâmetros inválidos e cria um
`Pagination` válido. `ApiPath<ListId>` interpreta o ID quando a listagem é de
tarefas de uma lista.

O caso de uso pede ao repositório até `limit + 1` registros. `Page::from_fetched`
detecta a linha extra, calcula `has_more` e mantém somente `limit` itens.
`PageResponse::from_page` converte as entidades para DTOs HTTP.

Na listagem de tarefas, o repositório distingue `None` (lista inexistente) de
`Some(Vec::new())` (lista existente sem itens naquela página). Essa decisão não
depende de uma segunda consulta que poderia observar outro estado do banco.

## Caminho dos erros

```text
erro de domínio ou de driver/pool
  -> erro do contrato de repositório ou do caso de uso, quando aplicável
  -> conversão da feature em infra/http/error.rs
  -> ApiError
  -> IntoResponse em infra/http/error/response.rs
  -> status + ErrorResponse JSON
```

`?` devolve o erro ao chamador e usa `From` quando essa conversão está implementada.
`thiserror` gera parte dessas implementações e das mensagens; ele não responde ao
HTTP sozinho. Erros de parsing do banco são convertidos em falha de persistência,
pois indicam um registro que não pôde ser reconstruído como entidade válida.

`error/rejections.rs` trata os erros dos extractors. No caso do corpo com prazo
esgotado, percorre `source()` para reconhecer um `TimeoutError` encapsulado pelo
extractor JSON e produzir `408`, em vez de tratá-lo como JSON malformado.

Erros internos mantêm suas causas para os logs. As respostas de persistência e
indisponibilidade não enviam SQL nem os detalhes do driver ao cliente.

## Ao encerrar

Sinais iniciam o encerramento gracioso: o servidor deixa de aceitar conexões e
aguarda os pedidos em andamento. Depois de 15 segundos, o servidor força o
encerramento e retorna `ShutdownTimeout`. Startup reconhece esse erro e evita
que o runtime espere indefinidamente por tarefas remanescentes.

Durante as operações, o empréstimo do pool deve durar até o fim do uso de linhas,
statements e transações. Em erros ou cancelamentos, conexões com transação aberta
são descartadas, liberando o bloqueio em vez de ficarem ociosas dentro do pool.
Veja o [guia do pool](database-pool.md) para o detalhamento dessa responsabilidade.
