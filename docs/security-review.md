# Revisão de segurança e critérios de entrega

## O que existe
API Axum com cadastro/login, Argon2, JWT HS256, consultas SQL parametrizadas, filtro de tarefas por user_id, PostgreSQL e migrations. As rotas são documentadas no README com base em src/routes.rs.

## Alterações propostas
- PATCH com distinção entre campo ausente e null.
- Retirada de Debug de estruturas que podem conter senhas, hashes, tokens ou configurações sensíveis. Erros SQL registrados sem mensagem bruta do banco.
- Limites de tamanho de senha no login e validação adicional de configuração.
- Testes adicionais de JWT e isolamento de contas.
- Portas Compose vinculadas a loopback e segredo JWT obrigatório.
- CI acionável manualmente, com timeout e cancelamento de execuções obsoletas.

## Antes do merge
- Executar cargo fmt --all, cargo clippy --all-targets --all-features -- -D warnings e cargo test --all com a toolchain declarada e PostgreSQL descartável; revisar as mudanças geradas.
- Confirmar o comportamento do PATCH e isolamento entre usuários na integração.
- Gerar Cargo.lock usando Cargo, revisar dependências e validar build reproduzível.
- Revisar alertas Dependabot e não mesclar upgrades incompatíveis sem testes.
- Testar inicialização Docker e configurar TLS para qualquer acesso remoto.
- Implementar rate limiting e limitação de concorrência do hash de senha; validar carga e políticas de expiração/revogação.

## Evidência
Alterações publicadas em branch de revisão. Nesta rodada não foi possível executar Rust/Cargo ou PostgreSQL localmente. Nenhum resultado de teste foi certificado. CI remota requer confirmação de execução real. Não houve deploy, alteração de dados ou migração em produção.
