# etapas de implementação — vapourust

este arquivo indexa todas as etapas principais em ordem de dependência e prioridade. cada etapa possui seu próprio `.md` em `docs/stages/` dividido em **ondas paralelas** (`wave 1`, `wave 2`, ...) para execução segura por múltiplos agentes simultaneamente sem conflito de arquivos.

## ordem de execução e dependências

```mermaid
flowchart TD
  S0[00: Fundação GPUI + CI Local] --> S1[01: Coexistência e Biblioteca Local]
  S0 --> S2[02: Auth Credenciais/QR + steam-net]
  S1 --> S3[03: UI Nativa, Context Menus e Deck Mode]
  S2 --> S3
  S2 --> S4[04: WebView Ultraleve]
  S3 --> S4
  S2 --> S5[05: Amigos e Chat]
  S3 --> S5
  S1 --> S6[06: Storage, Launch/Proton e Steam Cloud]
  S3 --> S6
  S6 --> S7[07: Overlay, Screenshots e SteamVR]
  S7 --> S8[08: Controller e Remote Play]
```

## índice de etapas

| etapa | prioridade | foco | documento |
|---|---|---|---|
| 00 | extrema | workspace Rust, GPUI Wayland/GPU, temas, ícones, CI local | [00-foundation-ci.md](file:///home/dasher/projects/vapourust/docs/stages/00-foundation-ci.md) |
| 01 | extrema | setup inicial, coexistência com Steam oficial, VDF/ACF, biblioteca local | [01-coexistence-local-library.md](file:///home/dasher/projects/vapourust/docs/stages/01-coexistence-local-library.md) |
| 02 | extrema | `steam-net` seguro (rate limit/cache), login por credenciais e QR code | [02-auth-steam-net.md](file:///home/dasher/projects/vapourust/docs/stages/02-auth-steam-net.md) |
| 03 | extrema | UI nativa completa (Library, Game Detail, Settings Bento, Context Menus, Deck Mode) | [03-native-ui-shell-menus.md](file:///home/dasher/projects/vapourust/docs/stages/03-native-ui-shell-menus.md) |
| 04 | extrema | navegador integrado ultraleve com contexto de sessão Steam | [04-lightweight-webview.md](file:///home/dasher/projects/vapourust/docs/stages/04-lightweight-webview.md) |
| 05 | extrema | lista de amigos, presença, chat em abas, uploads e modais | [05-friends-chat.md](file:///home/dasher/projects/vapourust/docs/stages/05-friends-chat.md) |
| 06 | alta | storage (drives/mover/verificar), execução nativa/Proton e Steam Cloud | [06-storage-cloud-launch.md](file:///home/dasher/projects/vapourust/docs/stages/06-storage-cloud-launch.md) |
| 07 | alta | Steam Overlay (HUD/FPS), Screenshots (captura/upload) e SteamVR | [07-overlay-screenshots-vr.md](file:///home/dasher/projects/vapourust/docs/stages/07-overlay-screenshots-vr.md) |
| 08 | MTP | Controller (Steam Input) e Remote Play (reaproveitando runtime original) | [08-controller-remote-play.md](file:///home/dasher/projects/vapourust/docs/stages/08-controller-remote-play.md) |

## regra de paralelismo entre agentes
- tarefas dentro da **mesma onda** tocam conjuntos disjuntos de arquivos/crates e podem rodar em paralelo.
- uma nova onda só começa após o merge/validação da onda anterior no CI local (`./scripts/ci-local.sh`).
