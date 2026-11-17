# Custo das conexões e da preparação SQL

Este experimento mede componentes do acesso ao Turso local antes de decidir se
vale reutilizar conexões e preparar consultas com cache. Inclui agora o pool real
da aplicação, além dos casos isolados. É separado do benchmark HTTP.

Na raiz do monorepo:

```sh
pnpm bench:db:api
```

O comando compila um teste manual em release e executa somente esse teste, em
série. A compilação pode levar alguns minutos na primeira execução. O teste fica
ignorado em `verify:api`; executar a verificação habitual não gera essa carga.

## Ambiente e casos

Um banco temporário em arquivo recebe as migrations da aplicação, 100 listas e
200 tarefas na primeira lista, com descrições de 256 caracteres. O banco do
projeto e seu `.env` não são usados. O diretório temporário é removido ao final,
inclusive quando o teste retorna erro; encerramento abrupto pode impedir a limpeza.

São 23 casos com sete repetições de 1.000 amostras por caso. Cada repetição tem
100 operações de aquecimento. A ordem dos casos é rotacionada e invertida para
reduzir o favorecimento de uma posição fixa. As etapas são cronometradas com
`Instant`; a preparação dos dados e a geração do relatório ficam fora da medição.

| Caso | Trecho cronometrado |
| --- | --- |
| `timer_overhead` | Consultar o cronômetro e calcular o tempo decorrido. |
| `connection_create` | Criar uma conexão com `database.connect()`. |
| `busy_timeout` | Configurar o timeout numa conexão nova já criada. |
| `foreign_keys` | Preparar e executar `PRAGMA foreign_keys = ON` numa conexão nova. |
| `connection_configured` | Criar e configurar pela função `connect()` da aplicação. |
| `connection_lifecycle` | Criar, configurar e descartar a conexão. |
| `pool_checkout_return` | Adquirir, verificar no reuso e devolver uma conexão pelo pool real aquecido. |

Os demais casos usam as consultas reais de paginação de listas e tarefas, sem
duplicar o SQL no experimento. As constantes são disponibilizadas ao benchmark
somente na compilação dos testes.

Para cada consulta, medimos:

- `prepare_fresh`: preparação comum em conexão nova, já configurada;
- `prepare_reused`: preparação comum em conexão reutilizada;
- `cached_miss`: primeira chamada de `prepare_cached()` em conexão nova;
- `cached_hit`: chamada com cache aquecido em conexão reutilizada;
- `read_fresh`: criar, configurar, consultar, consumir a página e descartar;
- `read_reused`: consultar e consumir a página numa conexão reutilizada;
- `read_cached`: consultar com `prepare_cached()` e consumir a página numa
  conexão reutilizada, com cache aquecido;
- `read_pooled`: adquirir pelo pool real de produção, consultar sem cache SQL
  explícito, consumir a página e devolver a conexão.

As leituras consomem e conferem 51 linhas, como a busca de `limit + 1` para uma
página de 50 registros. A construção dos parâmetros ocorre antes do cronômetro.
Não há conversão das linhas para entidades de domínio ou respostas JSON.

Nos componentes isolados, criação prévia e descarte dos recursos ficam fora do
tempo medido. O descarte faz parte de `connection_lifecycle` e `read_fresh`.
Os casos `pool_checkout_return` e `read_pooled` incluem aquisição, verificação
e devolução pelo pool. Seu tamanho e prazos são registrados no JSON. O pool é
criado antes do aquecimento, usa as configurações de produção e permanece
aberto por repetição. Como a execução é serial, uma conexão é suficiente nesses
casos; não há disputa pelas outras vagas.
Casos que usam conexões novas não mantêm uma conexão auxiliar aberta. Casos de
reuso mantêm uma conexão por repetição, inclusive durante o aquecimento.

## Resultados e interpretação

O diretório impresso em `target/bench-results/database-…` contém:

- `summary.md`: mediana das médias das sete repetições e seu mínimo e máximo;
- `summary.json`: amostras em nanossegundos, estatísticas de cada repetição,
  SQL, configuração, versões, máquina e hashes do executável e do `Cargo.lock`;
- `test-output.log`: saída do teste manual.

Os valores da tabela são **microssegundos por operação**: 1.000 µs equivalem a
1 ms. A faixa mínimo–máximo descreve as médias observadas; não é um intervalo de
confiança. Os percentis de cada repetição estão no JSON, sem agregação entre elas.
O custo do cronômetro não é subtraído; valores próximos dele têm baixa precisão
relativa. Não some as medianas dos componentes para estimar uma requisição.

O runtime Tokio usa uma thread, sem concorrência e sem tráfego HTTP. Não há
escritas durante a medição, disputa por conexões, bloqueios de escritores ou cache
de disco deliberadamente frio. O experimento mede o pool real em uso serial,
incluindo aquisição, verificação e devolução, mas não o custo da fila sob
concorrência. O benchmark HTTP cobre a carga simultânea.
Os resultados não descrevem o futuro banco remoto.

O reuso também pode preservar caches internos de dados. A diferença entre
`read_fresh` e `read_reused` não representa somente o custo de `connect()`;
compare os componentes isolados e a operação completa separadamente.

Evite compilações, testes e outras cargas pesadas durante a execução. Para
investigar variação entre execuções, repita o comando e preserve seus relatórios.
Tudo em `target` é ignorado pelo Git e pode ser apagado por `cargo clean`.

## Código do experimento

`src/infra/turso/database/benchmark/` contém a coordenação em `mod.rs`, os casos
em `cases.rs` e a preparação e limpeza do banco em `fixtures.rs`.
`scripts/benchmark/database.mjs` executa o teste, registra o ambiente e organiza
os relatórios. O teste pode ser executado diretamente pelo Cargo, mas o script
acrescenta os metadados e o resumo legível.
