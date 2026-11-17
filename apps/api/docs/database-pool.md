# Pool de conexões Turso

A API utiliza `deadpool::managed` para compartilhar até **cinco conexões** entre
todos os repositórios de listas e tarefas. O pool é criado na inicialização,
antes das migrations. Obter a primeira conexão e aplicar as migrations também
verifica o acesso ao banco antes de abrir o servidor HTTP.

As conexões são criadas conforme a demanda. Clonar `DatabasePool` compartilha o
mesmo pool; não cria outro conjunto de cinco conexões.

## Limites

Os valores ficam em `src/config/database.rs`:

| Configuração | Valor |
| --- | --- |
| Conexões máximas | 5 |
| Espera por vaga | 2 segundos |
| Criação da conexão | 2 segundos |
| Verificação para reuso | 2 segundos |
| Espera por bloqueios do banco (`busy_timeout`) | 2 segundos |

Os prazos pertencem a etapas diferentes; dois segundos não são um limite total
para toda a operação. Não há conexões extras acima do tamanho configurado.
Cinco é um ponto inicial de configuração, não uma capacidade ideal comprovada
para todos os ambientes.

As 32 vagas de requisições HTTP continuam sendo um limite separado. Uma
requisição aceita pode aguardar por uma das cinco conexões. Esgotar a espera do
pool retorna o mesmo erro JSON `503 service_unavailable` usado para indisponibilidade
temporária do banco. Detalhes ficam somente nos logs. Devolver uma conexão permite
atender novos pedidos sem reiniciar a API.

## Caminho de uma operação

```text
startup -> abre o banco -> cria DatabasePool -> aplica migrations
        -> AppState -> serviços de cada feature -> repositórios

operação SQL -> pool.get().await -> PooledConnection
             -> consulta e consumo dos resultados
             -> devolução automática ao sair do escopo
```

O manager cria conexões independentes com `database.connect()`, configura o
timeout de bloqueios e habilita as chaves estrangeiras. Antes de reutilizar uma
conexão, rejeita transações pendentes, restaura o timeout e consulta
`PRAGMA foreign_keys`. Essa consulta verifica o funcionamento pelo fluxo normal
do driver e confirma que as chaves estrangeiras continuam habilitadas. Uma
conexão inválida é descartada e substituída pelo pool.

`PooledConnection` mantém o empréstimo durante a operação. Ao ser descartada,
ela verifica se a conexão continua em autocommit. Uma transação ainda aberta,
um erro nessa verificação ou um panic faz a conexão ser retirada do pool e
descartada imediatamente. Isso evita reter um bloqueio de escrita no pool após
erro ou cancelamento. As conexões saudáveis são devolvidas para reuso.

Mantenha o empréstimo vivo até consumir ou descartar todos os `Rows`, `Statement`
e transações. Não clone a conexão interna para continuar usando-a depois de
devolver o empréstimo. Os repositórios retornam entidades do domínio e não
objetos do driver.

As consultas dos repositórios continuam usando `query()` e `execute()`, sem
ativar cache SQL explícito. O experimento de cache permanece separado para
permitir avaliar o efeito do pool.

## Onde encontrar o código

| Arquivo | Responsabilidade |
| --- | --- |
| `src/infra/turso/database.rs` | Abre o banco e aplica as migrations pelo pool. |
| `src/infra/turso/pool/mod.rs` | Configura o Deadpool e oferece `get()`. |
| `src/infra/turso/pool/manager.rs` | Cria e verifica conexões. |
| `src/infra/turso/pool/connection.rs` | Mantém o empréstimo e descarta transações pendentes. |
| `src/features/<feature>/infra/turso/error.rs` | Traduz erros do pool para os erros do contrato do repositório. |
| `src/infra/turso/pool/tests/` | Verifica limites, reuso, recuperação e cancelamentos. |

## Medir

```sh
pnpm verify:api
pnpm bench:db:api
pnpm bench:api
```

O [experimento do banco](database-performance.md) compara conexões novas, reuso
serial e o pool real, incluindo a verificação e a devolução. O
[benchmark HTTP](performance.md) inclui o efeito da fila e da concorrência.
Execute-os separadamente e preserve os relatórios antes e depois para comparar.
