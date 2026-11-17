# Contrato HTTP

[Índice da documentação](README.md)

O endereço padrão é `http://127.0.0.1:8000`. Os exemplos abaixo usam esse endereço
e os hosts permitidos padrão. Não é necessário enviar token ou identificar usuário.
Todos os dados são compartilhados entre os clientes.

## Rotas

| Método | Caminho | Sucesso | `operation_id` no OpenAPI |
| --- | --- | --- | --- |
| `POST` | `/lists` | `201`, lista criada | `createList` |
| `GET` | `/lists` | `200`, página de listas | `listLists` |
| `GET` | `/lists/{id}` | `200`, lista | `getList` |
| `PUT` | `/lists/{id}` | `200`, lista atualizada | `updateList` |
| `DELETE` | `/lists/{id}` | `204`, sem corpo | `deleteList` |
| `POST` | `/tasks` | `201`, tarefa criada | `createTask` |
| `GET` | `/lists/{id}/tasks` | `200`, página de tarefas | `listTasks` |
| `PUT` | `/tasks/{id}` | `200`, tarefa atualizada | `updateTask` |
| `DELETE` | `/tasks/{id}` | `204`, sem corpo | `deleteTask` |

Há também `GET /health`, que retorna o texto `API funcionando`, e
`GET /openapi.json`, que entrega o documento OpenAPI. O health check confirma que
o servidor responde; não testa o banco. Essas duas rotas não são operações de
negócio registradas pelos atributos `utoipa::path`.

Não existem `GET /tasks` nem `GET /tasks/{id}`. Para consultar tarefas, use a
listagem da lista à qual pertencem.

## Listas

Criar uma lista:

```sh
curl -i http://127.0.0.1:8000/lists \
  -H 'Content-Type: application/json' \
  -d '{"name":"Compras"}'
```

Resposta `201`, com um UUID gerado pela aplicação:

```json
{"id":"51d8854e-0f56-4891-810f-5ce1e056bde2","name":"Compras"}
```

Para os próximos exemplos, substitua os IDs pelos valores realmente retornados:

```sh
LIST_ID='51d8854e-0f56-4891-810f-5ce1e056bde2'

curl -i "http://127.0.0.1:8000/lists/$LIST_ID"

curl -i -X PUT "http://127.0.0.1:8000/lists/$LIST_ID" \
  -H 'Content-Type: application/json' \
  -d '{"name":"Compras da semana"}'
```

O nome é obrigatório, tem espaços das extremidades removidos e deve conter entre
1 e 100 caracteres após essa remoção. Nomes iguais são permitidos. A atualização
devolve a mesma estrutura da criação, com o nome atualizado e o ID preservado.

## Tarefas

Crie uma tarefa usando o ID de uma lista existente:

```sh
curl -i http://127.0.0.1:8000/tasks \
  -H 'Content-Type: application/json' \
  -d "{\"list_id\":\"$LIST_ID\",\"name\":\"Comprar pão\",\"description\":\"Na padaria\"}"
```

Exemplo de resposta `201`:

```json
{
  "id": "e78f3bd9-69a3-4163-9153-1d11425beac9",
  "list_id": "51d8854e-0f56-4891-810f-5ce1e056bde2",
  "name": "Comprar pão",
  "description": "Na padaria"
}
```

Os campos usam `snake_case`: o campo é `list_id`, não `listId`. `name` é
obrigatório, passa por trim e aceita até 200 caracteres. `description` aceita
até 5.000 caracteres, preserva espaços e pode estar ausente, ser `null` ou ser
uma string vazia. Ausente e `null` significam ausência de descrição; `""` é uma
descrição presente e vazia. A resposta sempre contém a chave `description`.

Atualizar uma tarefa:

```sh
TASK_ID='e78f3bd9-69a3-4163-9153-1d11425beac9'

curl -i -X PUT "http://127.0.0.1:8000/tasks/$TASK_ID" \
  -H 'Content-Type: application/json' \
  -d '{"name":"Comprar pão integral","description":null}'
```

`PUT` exige `name`. Omitir `description` também remove a descrição anterior,
assim como enviar `null`; não é uma atualização parcial que preserva campos
omitidos. Não há campo para transferir a tarefa para outra lista.

Nos corpos de criação e atualização, campos desconhecidos são rejeitados.
Por exemplo, não envie `id` ao criar nem `list_id` ao atualizar uma tarefa.
Os limites de texto contam `chars()` de Rust, não bytes nem caracteres visuais
compostos por vários valores Unicode.

## Listagens e paginação

```sh
curl -i 'http://127.0.0.1:8000/lists?limit=20&offset=0'
curl -i "http://127.0.0.1:8000/lists/$LIST_ID/tasks?limit=20&offset=0"
```

As duas rotas retornam o mesmo envelope, com o DTO correspondente em `items`:

```json
{
  "items": [],
  "pagination": {"limit":20,"offset":0,"has_more":false}
}
```

| Parâmetro | Padrão | Valores aceitos |
| --- | --- | --- |
| `limit` | `50` | Inteiro entre `1` e `100`. |
| `offset` | `0` | Inteiro entre `0` e `4294967295`. |

Parâmetros desconhecidos, repetidos ou inválidos retornam `400`. As páginas são
ordenadas por nome e ID. Para a próxima página, some `limit` a `offset` enquanto
`has_more` for verdadeiro. Não há contagem total de registros.

Lista existente sem tarefas, ou página além dos itens existentes, retorna `200`
com `items: []`. Lista inexistente retorna `404` na listagem de tarefas, mesmo
com offset alto. Alterações entre requisições podem deslocar registros entre
páginas; não há uma fotografia única de todas as páginas.

## Exclusão

Depois dos exemplos de criação e consulta:

```sh
curl -i -X DELETE "http://127.0.0.1:8000/tasks/$TASK_ID"
curl -i -X DELETE "http://127.0.0.1:8000/lists/$LIST_ID"
```

Sucesso retorna `204` sem JSON. Excluir uma lista também exclui suas tarefas.
Excluir novamente um recurso que já não existe retorna `404`.

## Erros

Os extractors, handlers e middlewares da aplicação usam este envelope:

```json
{"code":"invalid_request","message":"o nome da lista não pode ser vazio"}
```

| Status | `code` | Situação |
| --- | --- | --- |
| `400` | `invalid_request` | Nome/descrição, UUID ou paginação inválidos. |
| `400` | `invalid_host` | Host ausente, malformado, duplicado ou conflitante. |
| `403` | `host_not_allowed` | Host válido fora da allowlist. |
| `404` | `not_found` | Recurso ou rota inexistente. |
| `405` | `method_not_allowed` | Método incompatível com a rota; preserva o cabeçalho `Allow`. |
| `408` | `request_timeout` | Recebimento do corpo ultrapassou 10 segundos. |
| `400`, `413`, `415`, `422` | `invalid_json` | Sintaxe inválida, corpo grande, Content-Type incompatível ou formato de dados incompatível. |
| Conforme rejeição do Axum | `invalid_path` | Falha de extração do caminho; UUID inválido tratado por `ApiPath` usa `invalid_request`. |
| `503` | `overloaded` | As 32 vagas de requisições estão ocupadas. |
| `503` | `service_unavailable` | Banco ocupado ou pool temporariamente indisponível. |
| `500` | `internal_error` | Falha interna, incluindo persistência; detalhes ficam nos logs. |

Por exemplo, `{"name":` produz JSON inválido (`400`), enquanto `{"name":123}`
ou um campo desconhecido produz formato incompatível (`422`). Nome composto
apenas por espaços é JSON válido, mas viola a regra de domínio (`400`).

Esse envelope não cobre falhas que impedem a mensagem de chegar ao Router:
rejeição do protocolo HTTP, estouro do limite TCP ou prazo dos cabeçalhos podem
encerrar a conexão sem resposta JSON. Consulte os
[limites operacionais](../README.md#capacidade-e-prazo-dos-cabeçalhos).

## OpenAPI e futuro cliente web

```sh
curl http://127.0.0.1:8000/openapi.json
```

Os atributos nos handlers descrevem paths, corpos, schemas, respostas e
`operation_id`. `utoipa-axum` reúne as operações dos routers de cada feature.
O endpoint entrega JSON; não há interface Swagger UI instalada.

Os testes em `src/app/tests/` verificam comportamento e partes relevantes do
contrato, incluindo respostas de erro e schemas. O compilador não garante que
todo erro produzido esteja declarado no OpenAPI: ao alterar um handler ou
middleware, revise também os atributos e os testes. O frontend usará esse
contrato com Orval; a geração do cliente ainda não está implementada.
