# Arquitetura e escopo técnico

## Organização do código

src/routes.rs: rotas Axum; src/handlers: operações; src/auth.rs: JWT; src/config.rs: ambiente; migrations: esquema; src/state.rs: pool e estado.

## Fluxo de execução

```text
Cliente HTTP --> Axum --> autenticação e handlers --> SQLx --> PostgreSQL
```

## Estado da implementação

API de tarefas com autenticação e filtro de proprietário. PR #5 propõe hardening e testes adicionais. TLS, rate limiting e Cargo.lock pendentes.

A descrição considera a branch principal e identifica separadamente propostas em revisão. Um pull request não comprova que uma alteração foi integrada ou testada.

## Validação para entrega

Executar cargo fmt --all -- --check, cargo clippy --all-targets --all-features -- -D warnings e cargo test --all com PostgreSQL descartável e toolchain declarada. Não publicar Compose de desenvolvimento.

## Decisões de manutenção

Preservar compatibilidade e arquivos de usuários, revisar alterações por pull request quando houver impacto funcional e registrar somente resultados de testes efetivamente executados. Não incluir credenciais, dados de clientes ou artefatos de produção no repositório.
