# Medição de desempenho

O benchmark estabelece uma referência da API antes de otimizações. Ele compila e
executa o binário em **release**, mede requisições HTTP reais e salva os resultados.
O script de desenvolvimento continua usando `cargo run`, com o perfil de debug.

Para isolar a criação e configuração das conexões e a preparação SQL, veja o
[experimento de custos do banco](database-performance.md), executado com
`pnpm bench:db:api`.

## Executar pela raiz

```sh
pnpm build:api
pnpm start:api
```

`build:api` compila o binário otimizado. `start:api` compila se necessário e inicia
a API em release, usando seu ambiente e banco habituais. Como nos scripts de
desenvolvimento, o diretório de execução é `apps/api`.

Para medir o desempenho, execute separadamente:

```sh
pnpm bench:setup:api
pnpm bench:api
```

O setup instala [oha 1.16.0](https://github.com/hatoo/oha/tree/v1.16.0), com seu
lockfile, em `apps/api/target/bench-tools`. Não instala um executável global nem
adiciona dependências à API. A primeira instalação requer acesso ao crates.io e
pode levar alguns minutos, assim como a primeira compilação da API em release.
São necessários Rust/Cargo, Node.js e pnpm, já utilizados pelo monorepo.

`bench:api` também faz o setup se necessário e sempre verifica a compilação em
release antes de medir. Não é necessário deixar uma API rodando. O script inicia
suas próprias instâncias em `127.0.0.1`, com portas livres escolhidas pelo sistema.

Para conferir o funcionamento rapidamente:

```sh
pnpm bench:api --duration 1 --repetitions 1 --concurrency 1,32 --warmup 8
pnpm bench:api --help
```

## O que é medido

| Cenário | Requisição | Status esperado |
| --- | --- | --- |
| `health` | `GET /health` | `200` |
| `lists` | `GET /lists?limit=50&offset=0` | `200` |
| `tasks` | `GET /lists/{id}/tasks?limit=50&offset=0` | `200` |
| `create-task` | `POST /tasks` | `201` |

O script prepara 100 listas e 200 tarefas na primeira lista. Cada tarefa tem uma
descrição de 256 caracteres. O banco Turso é local, em arquivo temporário, com as
migrations da aplicação. O banco habitual e o `.env` do projeto não são usados.

Cada combinação de cenário, concorrência e repetição recebe uma cópia do mesmo
banco inicial, feita com a instância de preparação já encerrada. A API é iniciada,
recebe 64 pedidos de aquecimento com uma conexão e depois começa a medição. Isso
exclui compilação, inicialização e preparação dos tempos medidos. As escritas
acumulam tarefas durante cada medição, começando sempre com 264 tarefas após o
aquecimento padrão. As tarefas inseridas não passam para a medição seguinte.

Por padrão, são três repetições de cinco segundos, com 1, 8, 16 e 32 conexões
HTTP/1.1 e keep-alive. São 48 medições, cerca de quatro minutos mais a preparação.
A ordem de cenários e concorrências é invertida na segunda repetição. O gerador
usa dois workers e mantém uma requisição pendente por conexão. O script aguarda
os pedidos em andamento ao terminar cada intervalo e usa o tempo real informado
pelo `oha` para calcular a taxa. Cada pedido tem timeout de cinco segundos no
gerador; pedidos que atingem esse prazo aparecem como falhas de transporte.

Os logs da API usam `info`, como na configuração padrão, e são escritos em
arquivos por cenário. Para comparar o custo dos logs, é possível fazer outra
execução com `--log-level warn`; os eventos de inicialização ainda são mantidos.
Compare execuções com a mesma configuração de logs.

## Ler os resultados

Cada execução cria um diretório em `apps/api/target/bench-results/` e imprime seu
caminho. Ele contém:

- `summary.md`: tabela de resultados por repetição;
- `summary.json`: resultados, configuração, versões, máquina e hashes do binário
  e do `Cargo.lock`;
- arquivos `.json` por cenário: saídas brutas do aquecimento e da medição;
- arquivos `.log`: logs das instâncias temporárias.

**Sucessos/s** considera somente o status esperado do cenário. **p50**, **p95** e
**p99** são latências em milissegundos das respostas de sucesso: por exemplo, p95
de 10 ms significa que 95% dessas respostas levaram até 10 ms. Os percentis são
apresentados por repetição, sem calcular uma média de percentis.

As respostas `503`, outros status inesperados e falhas de transporte aparecem em
colunas separadas. Uma recusa rápida não aumenta a taxa de sucesso nem melhora
seus percentis. Um status `2xx` diferente do contrato invalida a medição. Erros
durante a carga ficam registrados no relatório; o comando não estabelece metas
de aprovação por latência ou taxa. Falhas na preparação ou execução encerram o
comando com erro.

O relatório registra conclusão, falha ou interrupção. `Ctrl+C` interrompe o
gerador e encerra a API iniciada pelo script. Os bancos temporários são removidos
ao final; resultados e logs são preservados. Encerramentos abruptos como
`SIGKILL` não permitem essa limpeza. Tudo em `target` é ignorado pelo Git e pode
ser removido por `cargo clean`; copie relatórios que deseje guardar.

## Comparar mudanças

Execute antes e depois da alteração, com a mesma máquina, parâmetros, dados,
perfil e configuração de logs. Evite compilações, testes e outras cargas pesadas
durante a medição. Observe as três repetições e os erros, além da taxa de sucesso.
`--duration` e `--repetitions` permitem ampliar a observação se houver variação.

Esta é uma carga local e fechada: os clientes aguardam a resposta antes de enviar
outro pedido, e compartilham CPU e disco com a API. A referência serve para
comparar mudanças neste ambiente; não determina a capacidade de produção nem
simula o futuro banco remoto do Turso, chegadas independentes, offsets profundos
ou uma mistura real de operações. O crescimento do banco no cenário de escrita
também depende da quantidade de inserções que cada versão consegue concluir.

## Manutenção dos scripts

Os módulos ficam em `scripts/benchmark/`. `index.mjs` coordena o fluxo; `tools.mjs`
resolve os binários; `server.mjs` controla a API; `fixtures.mjs` define os dados e
cenários; `case.mjs` executa uma medição; `load.mjs` chama o `oha`; `metrics.mjs` e
`report.mjs` interpretam e apresentam os resultados.

```sh
pnpm test:bench:api
pnpm verify:api
```

Os testes dos scripts verificam a interpretação dos resultados e das opções.
Eles fazem parte de `verify:api`, sem executar a carga de desempenho durante a
verificação habitual.
