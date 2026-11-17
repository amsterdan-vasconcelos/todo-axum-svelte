# API

API REST de listas e tarefas para aprendizado de Rust. Não possui usuários ou autenticação.
Usa Axum, utoipa e banco local Turso. O frontend SvelteKit será desenvolvido depois.

O [índice da documentação do backend](docs/README.md) reúne os capítulos sobre
regras, bibliotecas, pastas, fluxo das requisições, contrato HTTP e persistência,
além do roteiro de desenvolvimento e manutenção.

Para entender o código, comece pelo [guia de arquitetura](docs/architecture.md).
Ele mostra a inicialização, o caminho de uma requisição e onde alterar cada responsabilidade.

O [guia do pool](docs/database-pool.md) explica as cinco conexões compartilhadas,
os prazos, o descarte de transações pendentes e os testes de recuperação.

## Verificações

Execute os scripts na raiz do monorepo:

| Comando | Função |
| --- | --- |
| `pnpm format:api` | Formata o código Rust. |
| `pnpm format:check:api` | Verifica a formatação sem alterar arquivos. |
| `pnpm lint:api` | Executa Clippy em todos os targets, tratando warnings como erros. |
| `pnpm verify:api` | Verifica formatação, executa Clippy e roda os testes Rust e dos scripts de benchmark. |
| `pnpm build:api` | Compila a API em release. |
| `pnpm start:api` | Inicia a API em release. |
| `pnpm bench:setup:api` | Instala a versão fixada do gerador de carga local. |
| `pnpm bench:api` | Compila em release e mede a API com dados temporários. |
| `pnpm bench:db:api` | Mede em release os custos de conexão e preparação SQL num banco temporário. |
| `pnpm test:bench:api` | Executa os testes dos scripts de medição, sem gerar carga. |

O `verify:api` para na primeira falha e não formata o código automaticamente.

O [guia de desempenho](docs/performance.md) explica os cenários, parâmetros e
relatórios do benchmark, além dos limites da medição local.

## Paginação

As duas listagens usam `limit` e `offset`:

```http
GET /lists?limit=50&offset=0
GET /lists/{id}/tasks?limit=50&offset=0
```

`limit` é opcional, usa 50 por padrão e deve estar entre 1 e 100. `offset` é
opcional, usa 0 por padrão e deve estar entre 0 e 4.294.967.295. Parâmetros
inválidos, repetidos ou desconhecidos retornam `400` no formato JSON de erro.

```json
{
  "items": [],
  "pagination": {
    "limit": 50,
    "offset": 0,
    "has_more": false
  }
}
```

Os registros são ordenados por nome e ID. O banco busca no máximo `limit + 1`
registros para detectar a próxima página; o registro adicional não é enviado.
Uma página vazia de uma lista existente retorna `200`. Lista inexistente retorna
`404` na listagem de tarefas, independentemente do offset.

As listagens agora retornam um objeto paginado em vez de um array direto. Não há
contagem total. Inserções, exclusões e renomeações entre requisições podem deslocar
os itens; offsets grandes também podem exigir mais trabalho do banco.

## Limites de entrada

Nomes de listas aceitam até 100 caracteres e nomes de tarefas até 200, após remover
espaços das extremidades. A descrição é opcional e aceita até 5.000 caracteres,
preservando espaços e quebras de linha; texto vazio também é válido.

Os limites dos campos contam valores Unicode (`chars()`), e não bytes. Emojis
compostos podem ocupar mais de uma posição. Campos acima do limite retornam `400`.
O corpo JSON inteiro é limitado a 64 KiB (65.536 bytes); acima disso, retorna `413`.
O recebimento do corpo deve terminar em até 10 segundos, contando todo o período
de transferência. Enviar pequenos trechos não reinicia o prazo. Se ele esgotar,
a API responde `408` com código `request_timeout` no JSON de erro.

## Encerramento

`Ctrl+C` inicia o encerramento gracioso. No Unix, `SIGTERM` também é tratado.
A API deixa de aceitar novas conexões e aguarda as requisições em andamento
terminarem antes de encerrar com código `0`. Os logs registram o sinal recebido
e a conclusão do encerramento. Essa espera tem prazo de 15 segundos a partir do
sinal. Se esgotar, a API registra a falha, força o encerramento e sai com código `1`.

O encerramento forçado pode interromper operações pendentes. Sinais como
`SIGKILL` não permitem o encerramento gracioso.

## Configuração local

Na raiz do monorepo, crie sua configuração local a partir do exemplo:

```sh
cp apps/api/.env.example apps/api/.env
pnpm dev:api
```

A API carrega o `.env` do diretório de execução antes de inicializar o runtime,
os logs e as configurações. Com `pnpm dev:api`, esse diretório é `apps/api`.
Variáveis já definidas no ambiente têm prioridade sobre o arquivo.

O `.env` é opcional e ignorado pelo Git; o `.env.example` é versionado.
Erros de sintaxe ou de leitura do arquivo impedem a inicialização da API.

## Variáveis de ambiente

| Variável | Valor padrão |
| --- | --- |
| `API_BIND_ADDRESS` | `127.0.0.1:8000` |
| `DATABASE_PATH` | `todo.db` |
| `API_ALLOWED_HOSTS` | `localhost,127.0.0.1,[::1]` |
| `CORS_ALLOWED_ORIGINS` | `http://localhost:5173,http://127.0.0.1:5173` |
| `RUST_LOG` | `info` |

Para substituir os valores, execute na raiz do monorepo:

```sh
API_BIND_ADDRESS=127.0.0.1:8001 DATABASE_PATH=teste.db pnpm dev:api
```

O endereço deve conter um IP e uma porta. Um endereço inválido ou um caminho do
banco vazio impede a inicialização. Os valores padrão são usados quando as
variáveis não estão definidas.

Falhas de inicialização são exibidas em stderr com o contexto e a cadeia de causas,
sem mensagem de panic. A API encerra com código de saída `1` nesses casos.

Caminhos relativos são resolvidos a partir do diretório de execução da API.
Com `pnpm dev:api`, `teste.db` fica em `apps/api/teste.db`. O diretório pai do
banco precisa existir. Também é possível usar `DATABASE_PATH=:memory:` para um
banco temporário em memória.

## Logs

Por padrão, a API registra eventos a partir de `info`, incluindo método, padrão da rota,
status e duração de cada requisição. A duração é medida até a produção da resposta,
sem esperar pelo envio completo do corpo. Corpos, cabeçalhos e query strings não
são incluídos nos logs de acesso. IDs de recursos são substituídos pelo padrão,
como `/lists/{id}`. Caminhos desconhecidos usam `<unmatched>` e nunca são copiados
integralmente para esse campo do log.

Os logs são escritos em stderr. Para alterar o nível, execute na raiz do monorepo:

```sh
RUST_LOG=debug pnpm dev:api
```

Para detalhar apenas os módulos da API, mantendo as dependências em `info`:

```sh
RUST_LOG='info,todo_api=debug' pnpm dev:api
```

Uma configuração inválida em `RUST_LOG` impede a inicialização da API.

## CORS

Por padrão, a API autoriza o frontend em `http://localhost:5173` e
`http://127.0.0.1:5173`. Os métodos permitidos são `GET`, `POST`, `PUT` e `DELETE`,
com o cabeçalho `Content-Type`. O middleware atende automaticamente ao preflight
`OPTIONS`. Credenciais não são habilitadas.

Para substituir as origens padrão, execute na raiz do monorepo:

```sh
CORS_ALLOWED_ORIGINS='http://localhost:3000,https://todo.example.com' pnpm dev:api
```

Separe as origens por vírgula, sem caminhos ou barra final. Uma configuração vazia
ou inválida impede a inicialização da API. A variável pode ser definida no `.env`
ou diretamente no ambiente do processo.

As origens devem usar HTTP ou HTTPS, com host e porta válidos. Credenciais, query
strings e fragmentos também são rejeitados. A crate `url` normaliza a representação:
por exemplo, `http://LOCALHOST:80` equivale a `http://localhost`. IPv6 é aceito com
colchetes, como `http://[::1]:5173`.

Uma origem não autorizada não recebe `Access-Control-Allow-Origin`. O navegador
restringe o acesso à resposta; CORS não impede clientes como `curl` de usar a API.

## Hosts permitidos

`API_ALLOWED_HOSTS` define os nomes pelos quais a API pode ser acessada. O padrão é
`localhost,127.0.0.1,[::1]`. Uma configuração explícita substitui esse conjunto.
Use nomes separados por vírgula, sem esquema, porta, caminho ou curingas:

```dotenv
API_ALLOWED_HOSTS=localhost,127.0.0.1,[::1],api.example.com
```

As portas das requisições são validadas sintaticamente, mas a lista compara nomes
normalizados. Maiúsculas e minúsculas são equivalentes; IPv6 é normalizado e um
ponto final DNS é aceito. Hosts desconhecidos retornam `403` com `host_not_allowed`.
Hosts malformados, duplicados, ausentes no HTTP/1 ou conflitantes com uma URI
absoluta retornam `400` com `invalid_host`, quando a requisição chega ao Router.
O servidor HTTP pode rejeitar mensagens malformadas antes do Router.

A checagem também protege `/health`, `/openapi.json`, fallbacks e preflights.
`Origin`, `Forwarded` e `X-Forwarded-Host` não substituem o host de destino.
`CORS_ALLOWED_ORIGINS` configura as origens do frontend; `API_ALLOWED_HOSTS`
configura os nomes da API. São responsabilidades distintas.

## Capacidade e prazo dos cabeçalhos

O servidor atende HTTP/1 e admite até 64 conexões TCP simultâneas, incluindo
keep-alive e conexões que ainda estão enviando cabeçalhos. Conexões excedentes
são encerradas. O recebimento dos cabeçalhos tem prazo total de 10 segundos;
enviar novos trechos não reinicia esse prazo.

Há até 32 requisições em processamento compartilhadas entre as rotas. A vaga
cobre a leitura do corpo e a execução até produzir a resposta, sem aguardar seu
envio completo. O excesso recebe `503` com código `overloaded`, sem fila de espera.
Validações de host e preflights CORS são atendidos antes desse limite de handlers.
Sucesso, erros, cancelamentos e timeouts liberam as permissões automaticamente.

Esses limites controlam simultaneidade; não estabelecem cotas por minuto nem
limites para a quantidade de listas e tarefas armazenadas. O prazo do corpo é
independente do prazo dos cabeçalhos. Os valores estão em `src/config/http.rs`
e `src/config/server.rs`; não há variáveis de ambiente para alterá-los atualmente.

## Migrations e índices

As migrations versionadas ficam em `src/infra/turso/migrations/` e são executadas
na inicialização, em transação. Para alterar o esquema, adicione uma nova migration
e registre-a em `src/infra/turso/migrations.rs`; preserve os arquivos já aplicados.
O histórico precisa ser um prefixo conhecido, sem lacunas ou versões desconhecidas.

A migration 0003 adiciona `lists(name, id)` e `tasks(list_id, name, id)`, substituindo
o índice antigo de tarefas apenas por lista. Os testes dos repositórios verificam
os planos do SQL de produção. O índice de tarefas ajuda o filtro e a ordenação
interna; a consulta ainda ordena a página final. Offsets profundos continuam
podendo exigir mais trabalho do banco.
