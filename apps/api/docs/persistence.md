# Persistência e evolução do banco

[Índice da documentação](README.md)

O banco atual é local e acessado pela crate `turso`. `DATABASE_PATH` define o
arquivo; o padrão é `todo.db` no diretório de execução. A aplicação não está
configurada para acessar o serviço remoto Turso. `:memory:` é usado em diversos
testes e também pode ser configurado para execução temporária.

## Estrutura SQL

| Tabela | Colunas | Restrições principais |
| --- | --- | --- |
| `lists` | `id TEXT`, `name TEXT` | ID é chave primária; ambas as colunas são `NOT NULL`. |
| `tasks` | `id TEXT`, `list_id TEXT`, `name TEXT`, `description TEXT` | ID é chave primária; só a descrição aceita `NULL`; lista é chave estrangeira. |
| `schema_migrations` | `version INTEGER` | Chave primária que identifica cada migration aplicada. |

Os IDs são UUIDs produzidos pela aplicação e persistidos como texto, sem
autoincremento. A chave estrangeira `tasks.list_id` referencia `lists.id` com
`ON DELETE CASCADE`. Cada conexão é configurada com `PRAGMA foreign_keys = ON`;
declarar a chave no SQL sem habilitá-la na conexão não seria suficiente.

As regras de trim e tamanho de textos são implementadas nos newtypes do domínio,
não como `CHECK` no esquema atual. As consultas de leitura também reconstroem
esses tipos. Alterações manuais no banco podem produzir dados que o domínio
rejeita; a leitura então retorna erro de persistência, sem criar uma entidade
inválida silenciosamente. Os nomes não têm restrição de unicidade.

## Índices e páginas

| Índice | Consulta atendida |
| --- | --- |
| `lists(name, id)` | Ordenação da listagem de listas. |
| `tasks(list_id, name, id)` | Filtro por lista e ordenação interna da página de tarefas. |

A chave primária já oferece busca por ID. O índice composto de tarefas substitui
o índice antigo apenas por `list_id`. A consulta de tarefas usa uma subconsulta
paginada e `LEFT JOIN`; sua ordenação externa ainda pode exigir trabalho extra.
Os testes `query_plans.rs` verificam os planos das consultas de produção.

Valores de entrada são enviados como parâmetros SQL, com `?1`, `?2` etc. As
listagens usam `LIMIT` e `OFFSET`, buscando um item adicional para detectar
`has_more`. Índices não tornam offsets profundos gratuitos. Veja os
[benchmarks do banco](database-performance.md) para medir esses custos.

## Migrations

Os arquivos ficam em [infra/turso/migrations](../src/infra/turso/migrations):

| Versão | Arquivo | Mudança |
| --- | --- | --- |
| 1 | `0001_create_lists.sql` | Cria listas. |
| 2 | `0002_create_tasks.sql` | Cria tarefas, chave estrangeira e primeiro índice por lista. |
| 3 | `0003_index_listings.sql` | Adiciona índices compostos e remove o índice anterior de tarefas. |

[migrations.rs](../src/infra/turso/migrations.rs) mantém o registro ordenado em
`MIGRATIONS`, usando `include_str!` para incorporar o SQL ao binário. Criar um
arquivo SQL sozinho não o registra automaticamente.

Na inicialização, o executor abre uma transação `Immediate`, cria a tabela de
histórico se necessário e valida as versões já aplicadas. O histórico precisa
ser um prefixo do registro conhecido: por exemplo, `[1, 2]` é válido; `[1, 3]`
tem uma lacuna e `[1, 2, 3, 4]` contém uma versão desconhecida pelo binário atual.
O objetivo é impedir que uma aplicação continue com um esquema incompatível.

Todas as migrations pendentes e seus registros de histórico são aplicados na
mesma transação. Só depois há commit. Se uma falhar, o executor tenta rollback;
se o rollback também falhar, registra essa segunda falha e preserva o erro
original da migration como resultado. A inicialização não continua com falha de
migration.

Para evoluir o esquema:

1. Crie o próximo arquivo numerado em `migrations/`.
2. Registre a versão e o `include_str!` em `MIGRATIONS`.
3. Acrescente testes que partam do esquema anterior e confiram o resultado.
4. Verifique também constraints, exclusão em cascata e consultas afetadas.
5. Execute `pnpm verify:api` pela raiz.

Preserve migrations já aplicadas. O histórico guarda versões, não checksums do
conteúdo: editar um SQL antigo não atualiza bancos que já registraram sua versão.
O executor não oferece comandos de downgrade nem uma CLI separada de migration.

## Operações que precisam observar um estado consistente

### Criar tarefa

`save_task.rs` usa `INSERT ... SELECT ... WHERE EXISTS` para inserir somente se
a lista existir. O resultado informa `Created` ou `ListNotFound`. Não há uma
consulta de existência seguida de um INSERT independente, intervalo em que a
lista poderia desaparecer. A chave estrangeira continua sendo a proteção final
da relação entre as tabelas.

### Listar tarefas

`find_tasks_by_list.rs` consulta a lista e sua página de tarefas na mesma
instrução, usando `LEFT JOIN`. Nenhuma linha significa lista inexistente;
uma linha com os campos da tarefa nulos significa lista existente sem tarefas
naquela página. O adaptador devolve `None` ou `Some(Vec::new())`, respectivamente.
Assim, o handler consegue distinguir `404` de `200` com página vazia.

### Atualizar e excluir

`update_task.rs` usa transação e `UPDATE ... RETURNING` para devolver a tarefa
atualizada. Consome o resultado e valida a entidade antes do commit; uma falha
nessa reconstrução não deve confirmar uma alteração parcialmente aceita.

Na atualização de lista, o número de linhas alteradas indica se o ID existia.
O caso de uso monta a lista com o ID e o nome validados que enviou ao adaptador.
Exclusões também usam a quantidade de linhas afetadas. A exclusão das tarefas
da lista fica a cargo do `ON DELETE CASCADE`, sem um loop de DELETEs na aplicação.

## Pool, escopos e erros

Os repositórios usam um `DatabasePool` compartilhado, com até cinco conexões,
implementado sobre `deadpool::managed`. Cada operação pede uma conexão com
`pool.get().await?`; o empréstimo deve permanecer vivo até terminar de usar
rows, statements e transações. Ao sair do escopo, a conexão saudável volta ao
pool. Conexões com transação aberta ou em situação inválida são descartadas.

Não clone a conexão interna para fazê-la sobreviver ao empréstimo. Esse cuidado
é essencial para o limite do pool e para liberar bloqueios de escrita após
cancelamentos. O [guia do pool](database-pool.md) explica criação, reciclagem,
timeouts e recuperação em detalhes.

Os adaptadores traduzem erros do driver e do pool para os erros dos contratos
de cada feature. Causas originais são preservadas com `#[source]` e
`Box<dyn std::error::Error + Send + Sync>`. Banco ocupado e certos erros de
aquisição são classificados como indisponibilidade temporária; outras falhas,
incluindo constraints inesperadas, chegam ao tratamento interno. A camada HTTP
decide status e mensagem pública, sem expor detalhes SQL ao cliente.

As consultas de produção usam as operações normais de query/execute do driver.
Não há cache explícito de statements preparado pela aplicação. Os casos com
`prepare_cached` pertencem às medições experimentais, não aos repositórios.
