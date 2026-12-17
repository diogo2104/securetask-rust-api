# SecureTask API

Demonstração técnica de backend REST em Rust para gerenciamento privado de tarefas, com foco em autenticação, autorização e segurança.

## Funcionalidades documentadas
- Cadastro e login de usuários; JWT com expiração e hash Argon2id.
- CRUD de tarefas com autorização vinculada ao usuário.
- PostgreSQL e migrations SQLx.
- Logs estruturados, health check, limite de corpo de requisição e encerramento seguro.
- Docker Compose e workflow de CI com formatação, Clippy e testes.

## Tecnologias
Rust (Edition 2024), Axum 0.8, Tokio, SQLx 0.9, PostgreSQL, Argon2, JWT e Docker. Consulte `Cargo.toml` e `rust-toolchain.toml` para versões exatas.

## Arquitetura
```text
Cliente HTTP -> Axum / rotas -> autenticação / handlers -> SQLx -> PostgreSQL
```

## Executar localmente
```sh
git clone https://github.com/diogo2104/securetask-rust-api.git
cd securetask-rust-api
cp .env.example .env
```

No PowerShell, use `Copy-Item .env.example .env`. Configure um `JWT_SECRET` aleatório com no mínimo 32 bytes. Os valores do exemplo são destinados ao desenvolvimento local; substitua o segredo de demonstração por um segredo aleatório e exclusivo (por exemplo, gerado com `openssl rand -hex 32`). Nunca use credenciais reais no arquivo versionado. O Compose exige JWT_SECRET configurado e publica as portas da API e do PostgreSQL apenas em 127.0.0.1 nesta proposta.

```sh
docker compose up --build
curl http://localhost:8080/health
```

API local: http://localhost:8080. A resposta esperada do health check é `{"status":"ok"}` quando o PostgreSQL responde à consulta `SELECT 1`. A branch principal original publica as portas sem restrição de interface; a revisão usa loopback.

### Configuração e contrato

- `DATABASE_URL`: conexão PostgreSQL para execução direta do processo Rust. O Compose da branch principal utiliza uma conexão interna de desenvolvimento.
- `JWT_SECRET`: mínimo de 32 bytes, exclusivo por ambiente.
- `JWT_TTL_MINUTES`: inteiro de 1 a 1440, padrão 15.
- `PORT`: porta do processo, padrão 8080.

O manifesto SQLx utiliza `tls-none`; não implante com banco remoto que exija TLS sem habilitar e validar o suporte correspondente. O lockfile Cargo ainda precisa ser gerado e validado. Consulte [arquitetura e critérios de validação](docs/architecture-overview.md).

## Endpoints
| Método | Endpoint | Autenticação |
| --- | --- | --- |
| GET | `/health` | Não |
| POST | `/api/v1/auth/register` | Não |
| POST | `/api/v1/auth/login` | Não |
| GET | `/api/v1/users/me` | Bearer |
| GET / POST | `/api/v1/tasks` | Bearer |
| GET / PATCH / DELETE | `/api/v1/tasks/{id}` | Bearer |

## Exemplo de fluxo
```sh
curl -X POST http://localhost:8080/api/v1/auth/register \
  -H 'Content-Type: application/json' \
  -d '{"name":"Demo","email":"demo@example.com","password":"SENHA_DE_TESTE_123"}'
```

Faça login em `/api/v1/auth/login` com os dados cadastrados. Use o `access_token` retornado no cabeçalho `Authorization: Bearer SEU_TOKEN` para acessar as rotas protegidas.

## Atualização parcial de tarefas

Em PATCH, omitir `description` preserva o valor anterior; enviar `"description": null` remove a descrição; enviar texto altera o valor. Apenas o proprietário pode ler, alterar ou excluir sua tarefa.

## Testes e qualidade
Com PostgreSQL disponível e `DATABASE_URL` configurada:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
```

Para testes unitários: `cargo test --lib`. A revisão acrescenta testes de serialização PATCH, JWT (assinatura, expiração e emissor), requisições sem credenciais e isolamento de leitura, alteração, listagem e exclusão entre contas. Eles ainda precisam ser executados em ambiente Rust compatível. A CI está em `.github/workflows/ci.yml`. A existência do workflow não significa que a última execução tenha sido aprovada; consulte a aba Actions.

## Estrutura
- `src/handlers/`: handlers HTTP.
- `src/auth.rs`, `src/config.rs`: autenticação e configuração.
- `src/routes.rs`, `src/dto.rs`, `src/models.rs`: rotas e tipos.
- `migrations/`: schema versionado.
- `tests/`: testes de integração.

## Segurança
- Senhas com Argon2id; operações de hash em `spawn_blocking`.
- JWT HS256 com expiração, issuer e segredo configurável.
- Consultas parametrizadas e autorização por identificador de usuário.
- Limite de requisição de 64 KiB e tratamento de erros sem divulgar detalhes internos.
- `.env` e variantes privadas devem permanecer fora do Git.
- O container da API utiliza usuário sem privilégios conforme a configuração documentada.

## Antes de produção
Validar testes, configurar TLS, segredos fortes, rate limiting, backups, observabilidade e políticas de acesso. O SQLx está configurado com `tls-none`; não use essa configuração em uma conexão remota que exija TLS. Habilite um backend TLS compatível e valide a conexão antes da implantação. Limites de tentativas e concorrência de Argon2, rotação/revogação de JWT, paginação além dos 100 primeiros registros e geração de Cargo.lock reproduzível ainda são pendências. O ambiente Compose é exclusivamente para desenvolvimento local. Não reutilizar credenciais de desenvolvimento. Esta aplicação é uma demonstração técnica, não uma certificação de segurança.

**Autor:** Diogo Alessandro de Paula.

## Configuração segura do Docker Compose (proposta em revisão)

Antes de executar `docker compose up --build`, defina `POSTGRES_PASSWORD` no ambiente do terminal ou em um arquivo `.env` local ignorado pelo Git. Use uma senha exclusiva e forte (por exemplo, 64 caracteres hexadecimais, seguros para o formato da URL PostgreSQL); mantenha também `JWT_SECRET` exclusivo. A variável `DATABASE_URL` para execução direta deve ser configurada separadamente; não publique o valor. O Compose desta revisão rejeita senha ausente ou vazia. Exemplo para criar uma senha local (não cole a saída no Git): `openssl rand -hex 32`.

Em instalações existentes, alterar a variável não redefine automaticamente a senha do usuário no volume PostgreSQL. Faça backup e coordene a rotação da credencial no banco antes de alterar o ambiente; não remova volumes para corrigir autenticação. Esta mudança está sujeita à validação de inicialização e conexão com Docker/PostgreSQL.
