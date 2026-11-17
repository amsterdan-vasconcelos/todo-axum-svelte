# Guia de arquitetura

[Índice da documentação completa](README.md)

## Primeira leitura

A API organiza comportamento por feature. `list` e `task` repetem a estrutura
`domain`, `app` e `infra`. A infraestrutura compartilhada cuida de HTTP, processo
e banco. Os exemplos abaixo usam caminhos relativos a `apps/api`.

1. Leia `src/main.rs` e `src/startup.rs` para entender a inicialização.
2. Leia `src/config.rs` e `src/config/environment.rs` para encontrar as entradas.
3. Leia `src/app.rs` para ver rotas e middlewares, e `src/app_state.rs` para os serviços.
4. Acompanhe a criação de uma lista conforme a sequência abaixo.
5. Use `pnpm verify:api` na raiz do monorepo antes de concluir uma alteração.

## Onde encontrar cada responsabilidade

| Caminho | Responsabilidade |
| --- | --- |
| `src/main.rs` | Código de saída e apresentação de falhas de inicialização. |
| `src/startup.rs` | Orquestra configuração, logs, runtime, banco, sinais e servidor. |
| `src/config/environment.rs` | Única leitura das variáveis do processo. |
| `src/config/{server,http,database,logging}.rs` | Configurações e políticas agrupadas por assunto. |
| `src/config/dotenv.rs` | Carregamento opcional do `.env`. |
| `src/app.rs` | Composição de rotas, OpenAPI e middlewares. |
| `src/app_state.rs` | Compartilhamento dos serviços das features com `Arc`. |
| `src/features/<feature>/domain/` | Entidades e newtypes com invariantes. |
| `src/features/<feature>/app/usecases/` | Operações da aplicação. |
| `src/features/<feature>/app/interfaces/` | Contratos de repositório e seus resultados/erros. |
| `src/features/<feature>/infra/services.rs` | Montagem dos use cases com repositórios concretos. |
| `src/features/<feature>/infra/http/` | Requests, handlers, respostas, rotas e conversões de erros da feature. |
| `src/features/<feature>/infra/turso/` | Adaptador do contrato; operações SQL e reconstrução das entidades. |
| `src/infra/http/server.rs` | Execução e encerramento do servidor HTTP. |
| `src/infra/http/server/` | Admissão TCP, erros do servidor e seus testes. |
| `src/infra/http/error/` | Formato de erro público, respostas e conversões dos extractors. |
| `src/infra/http/hosts/` | Parsing e validação do destino HTTP. |
| `src/infra/turso/` | Abertura, pool compartilhado, configuração das conexões e migrations. |
| `src/infra/turso/pool/` | Criação, empréstimo, validação e devolução das conexões. |
| `src/shared/pagination.rs` | Tipos de paginação independentes do HTTP e do Turso. |

`domain` e `app` não importam Axum, Turso ou a infraestrutura. O adaptador Turso
implementa o contrato definido em `app`. A composição concreta acontece em
`infra/services.rs`, preservando a direção das dependências.

Não mova regras de domínio para a configuração global. Por exemplo, o limite de
`ListName` pertence à feature; a capacidade de conexões pertence ao servidor.

## Inicialização

```text
main
  -> startup::run
     -> carrega .env
     -> AppConfig::from_env (lê e valida todas as variáveis)
     -> inicializa logs com o filtro já validado
     -> cria runtime Tokio
     -> abre banco, cria pool e aplica migrations
     -> monta Router e AppState
     -> registra sinais e abre listener
     -> executa infra::http::server::serve
```

O `.env` é carregado antes das threads do runtime. Os valores do processo têm
prioridade. Parsing de CORS e hosts permanece perto de suas implementações HTTP,
mas esses módulos recebem valores explícitos e não leem o ambiente.

O servidor possui `ServerError`. `startup` converte esse erro para `StartupError`,
adicionando os contextos de inicialização que lhe pertencem. No esgotamento do
encerramento gracioso, o runtime não aguarda indefinidamente tarefas remanescentes.

## Ordem dos middlewares

`ServiceBuilder`, aplicado ao Router, escreve as camadas na ordem de entrada:

```text
trace -> hosts -> CORS -> concorrência -> prazo do corpo -> limite de tamanho
      -> extractors -> handler
```

As respostas percorrem a ordem inversa. A posição das camadas faz parte do
comportamento: hosts inválidos são rejeitados antes do CORS; preflights terminam
no CORS; respostas de sobrecarga de hosts válidos recebem os cabeçalhos CORS;
a concorrência inclui a espera pelo corpo. O trace observa inclusive rejeições.

`MatchedPath` vem do roteamento do Axum. Por isso o trace continua aplicado ao
Router, após a composição das rotas, registrando padrões em vez da URL recebida.

## Uma requisição completa: criar lista

```text
POST /lists {"name":"  Compras  "}
  -> ApiJson<CreateListRequest>
  -> desserialização e IntoCommand::into_command
  -> ListName::try_from (valida e remove espaços das extremidades)
  -> create_list handler
  -> state.lists.create.execute
  -> ListId::new e entidade List
  -> ListRepository::save
  -> TursoListRepository delega a save_list
  -> obtém uma conexão do pool compartilhado
  -> INSERT com parâmetros vinculados
  -> devolve a conexão ao encerrar a operação
  -> ListResponse
  -> 201 com JSON
```

`ApiJson<T>` entrega o resultado validado de `T::into_command`, não o DTO bruto.
Em listas, esse resultado pode ser apenas `ListName`; em tarefas, é uma struct
Command. Criar uma struct adicional só para uniformizar os nomes não é obrigatório.

`ApiPath` converte IDs da URL; `ApiPagination` converte a query string para tipos
validados. As regras dos newtypes continuam válidas também fora do HTTP.

## Erros

- Erros de domínio e aplicação permanecem perto de suas regras e contratos.
- Cada feature converte seus erros para `ApiError` em `infra/http/error.rs`.
- `src/infra/http/error.rs` define o erro compartilhado e reexporta `ErrorResponse`.
- `error/rejections.rs` traduz erros dos extractors, incluindo timeout encapsulado.
- `error/response.rs` define código, status, mensagem e logging das respostas.
- `startup/error.rs` descreve falhas ao iniciar; não representa respostas HTTP.

Detalhes internos de persistência são registrados, enquanto o cliente recebe
mensagens genéricas. As respostas continuam explicitadas nos atributos utoipa
dos handlers; os testes de contrato verificam status e schemas relevantes.

## Alterar ou adicionar uma operação

Siga `domain -> app -> infra` e procure primeiro o equivalente na outra feature.
Adicione somente regras e contratos necessários. Implemente o SQL num arquivo da
operação, delegue no adaptador, monte o serviço e registre o handler no router da
feature. `app.rs` une os routers; não recebe detalhes de cada endpoint.

As constantes `SQL` de listagem ficam nos arquivos das operações e são reutilizadas
pelos testes de plano de execução. Elas são internas ao adaptador, não contratos
públicos de aplicação.

Ao mudar um comportamento HTTP, atualize o OpenAPI e os testes relevantes. Ao
mudar o banco, adicione uma migration, sem reescrever migrations aplicadas.

## Testes

| Local | O que verifica |
| --- | --- |
| Testes junto de `domain` | Invariantes dos newtypes. |
| Testes de `app/usecases` | Decisões dos casos de uso com repositório de teste, quando necessário. |
| `<feature>/infra/turso/tests/` | Persistência real em memória, reconstrução, cascata e planos das consultas. |
| `src/app/tests/` | Router completo, requests, respostas, schemas e políticas HTTP. |
| `src/infra/http/server/` | Mecanismos do servidor, limites e prazo de encerramento. |
| `src/infra/turso/migrations/tests/` | Histórico, upgrade, preservação dos dados e rollback. |
| `tests/` | Binário real, TCP e sinais do processo. |
| `tests/support/http.rs` | Leitura de respostas completas UTF-8 com Content-Length, incluindo 100 Continue. |
| `tests/support/server.rs` | Inicialização e limpeza do processo de teste. |

Os testes de mensagens parciais usam sockets diretamente. O leitor compartilhado
não é um cliente HTTP genérico: não implementa chunked nem todos os protocolos.
Os cenários com sinais Unix são condicionados a `cfg(unix)`. Mantenha os testes no
final dos arquivos ou em submódulos, sem intercalá-los com a implementação.

## Complexidade que fica encapsulada

O wrapper TCP possui um socket e uma permissão de semáforo. Os traits de IO
delegam ao socket; a permissão dura enquanto a conexão existir, incluindo keep-alive.
Ao descartar o wrapper, a permissão é devolvida automaticamente. Não a libere ao
concluir uma única requisição: uma conexão pode atender outros pedidos depois.

No limite de handlers, a permissão acompanha o future até a produção da resposta.
Não crie um semáforo por rota nem espere numa fila ilimitada. Os testes verificam
compartilhamento de capacidade e liberação por sucesso, erro, cancelamento e timeout.
