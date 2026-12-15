# arquitetura — vapourust

## workspace Rust (crates planejados)
- `crates/vapourust-app`: binário principal, boot, detecção/coexistência com `~/.local/share/Steam`, orquestração de janelas (`Desktop` e `Deck Mode`).
- `crates/vapourust-ui`: componentes `gpui`, sistema de temas (tokens), ícones Lucide + carregador runtime de glyphs oficiais do Steam, context menus, modais, bento widgets e navegação por controle.
- `crates/vapourust-webview`: wrapper de webview ultraleve (ex: WRY/WebKitGTK ou CEF mínimo sob demanda) com injeção de cookies/sessão Steam e barra de endereços opcional.
- `crates/steam-net`: cliente de rede Steam (CM WebSocket/TCP, protobufs, autenticação por credenciais e QR code, rate limiter, backoff exponencial, cache SQLite).
- `crates/steam-local`: parser/escritor seguro de VDF/ACF (`libraryfolders.vdf`, `appmanifest_*.acf`, `localconfig.vdf`, `shortcuts.vdf`), detecção de drives/espaço e coexistence locking.
- `crates/steam-launch`: execução de jogos nativos Linux, Proton/Steam Linux Runtime, integração com SteamVR, Steam Cloud sync/conflict e hooks de Steam Overlay/Screenshots.
- `crates/steam-social`: estado de amigos, presença, chat em abas, upload de imagens/screenshots, notificações e convites.

## modelo de coexistência
- leitura não-destrutiva de `~/.local/share/Steam` (ou caminho configurado).
- estado exclusivo do `vapourust` (temas, cache SQLite, preferências extras) fica isolado em `~/.config/vapourust/` e `~/.cache/vapourust/`.
- escritas em arquivos compartilhados (`appmanifest`, `libraryfolders.vdf`, `localconfig.vdf`) usam escrita atômica (`tmp` + `rename`) e respeitam o formato exato do cliente oficial.
