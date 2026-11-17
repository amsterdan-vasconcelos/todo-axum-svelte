# Aplicação e regras

[Índice da documentação](README.md)

## Finalidade

O Todo Rust é um projeto de aprendizado de monorepo com pnpm, API REST em Rust e
futuro frontend SvelteKit. O backend permite organizar tarefas em listas como
“Escola” e “Compras”. Todos os dados pertencem ao mesmo espaço da aplicação:
qualquer cliente com acesso à API pode operar sobre eles.

Há duas features: `list` e `task`. Cada uma organiza seu domínio, seus casos de
uso e os adaptadores HTTP e Turso. A documentação usa “lista” para a entidade
`List` e “tarefa” para `Task`.

## Modelo de dados

```mermaid
erDiagram
    LISTS ||--o{ TASKS : contem
    LISTS {
        TEXT id PK
        TEXT name
    }
    TASKS {
        TEXT id PK
        TEXT list_id FK
        TEXT name
        TEXT description "opcional"
    }
```

Uma lista pode existir sem tarefas. Cada tarefa pertence a exatamente uma lista.
Excluir uma lista exclui suas tarefas por uma chave estrangeira com
`ON DELETE CASCADE`. Excluir uma tarefa preserva a lista e as demais tarefas.

Os IDs são UUIDs gerados pela aplicação antes da persistência. O cliente não
escolhe o ID de um novo registro. O banco os armazena como texto; as entidades
usam tipos específicos. UUID é um identificador, não um hash do conteúdo.

Nomes iguais são permitidos: não há restrição de unicidade por nome. Não existem
campos de usuário, autenticação, conclusão da tarefa, prioridade ou datas.

## Tipos do domínio

| Tipo | Conteúdo e responsabilidade |
| --- | --- |
| `List` | Entidade com `id: ListId` e `name: ListName`. |
| `ListId` | UUID de lista; geração com `new()`, parsing com `FromStr` e formatação com `Display`. |
| `ListName` | Nome validado e normalizado de uma lista. |
| `Task` | Entidade com `id`, `list_id`, `name` e descrição opcional. |
| `TaskId` | UUID de tarefa, distinto de `ListId` mesmo tendo a mesma representação. |
| `TaskName` | Nome validado e normalizado de uma tarefa. |
| `TaskDescription` | Texto validado de uma descrição. A ausência é representada por `Option`. |

São exemplos do pattern **newtype**: uma struct envolve um valor, restringe sua
construção e dá significado a ele. Isso evita trocar um `TaskId` por um `ListId`
acidentalmente e evita passar nomes inválidos para os casos de uso.

`TryFrom<String>` valida nomes e descrições. `as_str()` empresta o texto sem
copiá-lo; `into_inner()` consome o newtype e entrega a `String` às respostas HTTP.
Nomes que já chegam sem espaços nas extremidades reaproveitam a string recebida.
Entidades implementam `Clone` quando é necessário obter uma cópia explícita.

## Validações

| Campo | Regra |
| --- | --- |
| Nome da lista | Obrigatório, não vazio após `trim()`, até 100 caracteres. |
| Nome da tarefa | Obrigatório, não vazio após `trim()`, até 200 caracteres. |
| Descrição da tarefa | Opcional, até 5.000 caracteres, sem remover espaços ou quebras de linha. |
| Referência à lista | Precisa apontar para uma lista existente no momento da gravação. |

Os limites de texto contam valores Unicode com `chars()`, não bytes nem caracteres
visuais compostos. Espaços internos dos nomes são preservados. A descrição vazia
`""` é válida e é diferente de ausência (`null`).

No HTTP, os requests rejeitam campos desconhecidos. As regras do domínio
continuam sendo aplicadas em chamadas que não passam pelo HTTP e na reconstrução
de entidades a partir do banco.

## Operações e seus resultados

| Caso de uso | Resultado principal |
| --- | --- |
| `CreateList` | Gera o ID, salva e devolve a lista. |
| `GetList` | Devolve `Some(List)` ou `None` quando não existe. |
| `ListLists` | Devolve uma página de listas. |
| `UpdateList` | Atualiza o nome; devolve a lista atualizada ou `None`. |
| `DeleteList` | Devolve `true` se houve exclusão; `false` se não existia. |
| `CreateTask` | Gera o ID e salva; lista inexistente produz `ListNotFound`. |
| `ListTasks` | Devolve uma página; distingue lista inexistente de lista vazia. |
| `UpdateTask` | Atualiza nome e descrição; devolve a tarefa ou `None`. |
| `DeleteTask` | Devolve um booleano indicando se houve exclusão. |

O HTTP converte ausência de recurso em `404`. `None` ou `false` nesses contratos
não significam falha de conexão; erros de persistência viajam em `Result::Err`.

A atualização HTTP de tarefa exige o nome. Descrição ausente ou `null` remove a
descrição anterior. A atualização não aceita alterar `list_id`; não há uma
operação HTTP para mover a tarefa entre listas.

As listagens usam `limit` e `offset`, ordenam por nome e ID e informam `has_more`.
Não calculam uma contagem total. Consulte os formatos em [Contrato HTTP](http-api.md).

## Limites do escopo

O banco utilizado é local, em arquivo, ou temporário em memória nos testes. O
uso futuro do serviço remoto do Turso ainda exige outra integração e novas
medições. CORS e validação de host não substituem autenticação. A rota `/health`
apenas confirma que o servidor responde; não faz uma consulta ao banco a cada chamada.
