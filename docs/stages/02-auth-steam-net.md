# etapa 02 — autenticação (credenciais + QR) e `steam-net` seguro

- **prioridade:** extrema
- **dependências:** etapa 00

## escopo
implementar camada de rede Steam com segurança rigorosa contra rate limits, cache local em SQLite, e autenticação completa por credenciais + Steam Guard e por QR code.

## ondas paralelas

### wave 1 (paralelo: 3 agentes)
1. **rate limiter, backoff e cache SQLite** (`crates/steam-net/src/rate_limit.rs`, `crates/steam-net/src/cache.rs`)
   - token bucket conservador por endpoint, backoff exponencial com jitter em `429`/`5xx`, e cache SQLite em `~/.cache/vapourust/cache.db`.
   - **teste:** testes unitários de throttling e hit/miss de cache offline.
2. **transporte CM e protobufs base** (`crates/steam-net/src/cm.rs`)
   - cliente WebSocket/TCP para servidores CM da Steam com reconexão segura e mock server local para testes.
   - **teste:** testes de handshake contra mock server local (zero chamadas reais).
3. **armazenamento seguro de sessão** (`crates/steam-net/src/session.rs`)
   - persistir refresh token via Secret Service (Wayland/freedesktop keyring) com fallback criptografado.
   - **teste:** testes unitários de ciclo salvar/ler/revogar sessão.

### wave 2 (paralelo: 2 agentes)
1. **fluxo de login por credenciais + Steam Guard** (`crates/steam-net/src/auth_credentials.rs`)
   - encriptação RSA da senha, desafio Steam Guard (email/app) e troca por refresh token.
   - **teste:** testes contra fixtures gravados de respostas de autenticação.
2. **fluxo de login por QR code** (`crates/steam-net/src/auth_qr.rs`)
   - iniciar sessão QR (`BeginAuthSessionViaQR`), gerar matriz QR para renderização nativa em `gpui`, polling respeitando `interval` do servidor e renovação limpa ao expirar.
   - **teste:** testes contra mock de polling (`pending` -> `approved` / `expired`).

## critério de pronto
- login por credenciais e por QR code testados manualmente ao vivo em sessão única, com sessão reutilizada nos boots seguintes.
- zero chamadas à API real da Steam durante `./scripts/ci-local.sh`.
