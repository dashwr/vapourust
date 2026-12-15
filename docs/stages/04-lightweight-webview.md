# etapa 04 — navegador integrado ultraleve

- **prioridade:** extrema
- **dependências:** etapas 02 e 03

## escopo
integrar um webview ultraleve sob demanda (spawnado apenas quando o usuário abre rotas web) com contexto autenticado do Steam para `Store`, `Community`, `Profile`, `Points Shop`, `Discussions`, `Guides` e `Support`.

## ondas paralelas

### wave 1 (paralelo: 2 agentes)
1. **host de webview Wayland** (`crates/vapourust-webview/src/host.rs`)
   - encapsular WebKitGTK/WRY com perfil isolado em `~/.cache/vapourust/web/`, destruição limpa ao voltar para telas nativas (zero RAM em idle na Library).
   - **teste:** teste de ciclo abrir -> navegar -> fechar verificando liberação de processo.
2. **ponte de sessão e protocolo `steam://`** (`crates/vapourust-webview/src/session_bridge.rs`)
   - injetar cookies de sessão (`steamLoginSecure`, `sessionid`) obtidos na etapa 02 sem expor credenciais; interceptar links `steam://` (ex: `steam://run/<appid>`) e rotear de volta para a UI nativa.
   - **teste:** testes unitários de geração de cookies e parser de URLs `steam://`.

### wave 2 (paralelo: 1 agente)
1. **integração na shell GPUI** (`crates/vapourust-app/src/webview_router.rs`)
   - conectar abas `STORE`, `COMMUNITY`, `<USER>` e links da subnav do jogo ao host de webview, com barra de endereço opcional conforme configuração em `Interface`.
   - **teste:** teste ao vivo abrindo Store autenticado e retornando à Library nativa.

## critério de pronto
- páginas web do Steam abrem autenticadas dentro do cliente e liberam memória ao retornar à Library.
- `./scripts/ci-local.sh` verde.
