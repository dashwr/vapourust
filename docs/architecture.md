# arquitetura inicial

o projeto será organizado como um cargo workspace modular para isolar código `unsafe`/FFI da lógica de domínio e da interface gráfica.

## estrutura de crates planejada
```text
vapourust/
├── docs/                 # documentação e referências
├── crates/
│   ├── vapourust-sys/    # shim C++ (extern "C") + bindings FFI para steamclient.so
│   ├── vapourust-core/   # abstração segura: sessão, callbacks, apps, downloads, amigos, cloud, compat
│   ├── vapourust-cli/    # interface de linha de comando para testes, debug e MVP
│   └── vapourust-ui/     # interface gráfica nativa (sem CEF)
└── GEMINI.md
```

## camada FFI (`vapourust-sys`)
a `steamclient.so` expõe interfaces C++ via `CreateInterface` (vtables seguindo Itanium C++ ABI no linux).
- **estratégia recomendada:** um shim fino em C++ compilado no `build.rs` (via crate `cc` ou `cxx`) expondo funções `extern "C"` para o rust, evitando manipulação frágil de vtables manuais.
- **carregamento dinâmico:** `libloading` (`dlopen`/`dlsym`) para localizar e carregar `steamclient.so` em runtime, respeitando o manifest de versão compatível.
- **loop de eventos:** thread dedicada ou polling controlado chamando `Steam_BGetCallback` / `Steam_FreeLastCallback`, roteando callbacks e callresults para canais assíncronos (`tokio::sync`) no `vapourust-core`.

## camada de domínio (`vapourust-core`)
- **conta e auth:** login, 2FA, QR code, persistência de sessão.
- **biblioteca e manifestos:** leitura/escrita de arquivos VDF/ACF (`appmanifest_*.acf`, `libraryfolders.vdf`), coleções e sync com cloud.
- **downloads e depots:** controle de fila, limite de banda, seleção de beta branch, depot browser e histórico de builds.
- **execução e compatibilidade (linux):** montagem de ambiente (`SteamAppId`, `LD_LIBRARY_PATH`), integração com `steam-runtime` / `pressure-vessel`, proton/wine, execução de `.exe`/ferramentas (`winecfg`, `protontricks`) no prefixo e consulta à API do protondb.
- **social e extras:** lista de amigos, status, rich presence, chat, convites, achievements, workshop/mods e steam cloud filebrowser.

## decisões em aberto
- **framework GUI (`vapourust-ui`):** avaliar `iced`, `egui`, `gpui` ou `gtk4-rs` (critérios: listas grandes sem engasgos, suporte a avatares animados, HiDPI correto no wayland/x11, facilidade de estilização).
- **overlay em jogo:** definir posteriormente se será um processo separado injetável (similar ao `GameOverlayUI`) ou deixado para uma fase tardia.
- **páginas de loja/comunidade:** decidir entre manter fora do escopo (abrir no navegador do sistema) ou renderizar dados via APIs web/protobuf sem CEF.
