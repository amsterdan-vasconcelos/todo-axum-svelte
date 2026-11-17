# Documentação do backend

Este é o ponto de entrada da documentação da API de listas e tarefas do monorepo
Todo Rust. Os capítulos descrevem o código atual, incluindo o pool de conexões,
as proteções HTTP e os testes. O frontend ainda será desenvolvido.

## Roteiro para quem está chegando

| Ordem | Capítulo | O que você aprenderá |
| --- | --- | --- |
| 1 | [Aplicação e regras](application.md) | O que o sistema faz, quais dados guarda e quais regras aplica. |
| 2 | [Executar e manter](development.md) | Como iniciar, verificar, testar e evoluir o backend. |
| 3 | [Bibliotecas](dependencies.md) | Para que serve cada dependência direta e onde é usada. |
| 4 | [Mapa do código](code-map.md) | Onde encontrar cada responsabilidade e como as features se repetem. |
| 5 | [Fluxo de execução](request-flow.md) | Como uma requisição atravessa os extractors, use cases e banco. |
| 6 | [Contrato HTTP](http-api.md) | Rotas, formatos JSON, paginação, erros e exemplos de chamadas. |
| 7 | [Persistência](persistence.md) | SQL, migrations, índices, transações e reconstrução das entidades. |

Para uma primeira visão técnica mais curta, leia o [guia de arquitetura](architecture.md).
Para iniciar imediatamente, siga o [README da API](../README.md).

## Guias de consulta

- [Configuração e comportamento operacional](../README.md): `.env`, variáveis,
  CORS, hosts permitidos, logs e prazos HTTP.
- [Pool de conexões](database-pool.md): criação, empréstimo, verificação e descarte.
- [Desempenho HTTP](performance.md): carga em release com `oha`.
- [Custo das operações do banco](database-performance.md): medição isolada com
  conexões novas, reutilizadas, pool e cache SQL experimental.
- [Manifesto Rust](../Cargo.toml): dependências e recursos habilitados.
- [Exemplo de ambiente](../.env.example): variáveis para desenvolvimento local.

## Como usar esta documentação

Os links para código são relativos ao repositório. Nos textos, caminhos que
começam com `src/`, `tests/` e `scripts/` partem de `apps/api`. Os comandos pnpm
mostrados nos capítulos devem ser executados na raiz do monorepo, salvo indicação.

A documentação conceitual explica a intenção. O código define o comportamento
executado; `/openapi.json` expõe o contrato gerado pelos atributos dos handlers.
Ao alterar uma regra, um endpoint ou uma configuração, atualize também o capítulo
correspondente e seus testes. O OpenAPI não descobre sozinho todos os caminhos
de erro possíveis.

## Escopo atual

O backend está implementado em Rust, com Axum, Turso local e documentação OpenAPI.
SvelteKit, shadcn-svelte e Orval pertencem à próxima etapa do projeto. Não há
autenticação, usuários nem isolamento de dados por pessoa.
