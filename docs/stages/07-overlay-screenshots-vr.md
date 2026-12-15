# etapa 07 — Steam Overlay, Screenshots e SteamVR

- **prioridade:** alta (assim que possível)
- **dependências:** etapa 06

## escopo
HUD in-game (Steam Overlay), captura e upload de screenshots (com modal pós-jogo) e suporte a SteamVR reaproveitando os binários/fluxos originais.

## ondas paralelas

### wave 1 (paralelo: 3 agentes)
1. **Steam Overlay e FPS Counter** (`crates/steam-launch/src/overlay.rs`)
   - integração com layer Vulkan / `gameoverlayrenderer.so` (reaproveitando hook oficial onde possível) e renderização do HUD `Shift+Tab` + contador de FPS ancorado no canto escolhido em `Settings -> In Game`.
   - **teste:** teste ao vivo com aplicativo Vulkan de teste (`vkcube` / jogo real).
2. **captura e gerenciador de Screenshots** (`crates/steam-launch/src/screenshots.rs`, `crates/vapourust-ui/src/views/screenshots.rs`)
   - captura via atalho `F12`, salvamento compatível com `userdata/<id>/760/remote/`, modal pós-jogo para selecionar e postar via Steamworks.
   - **teste:** testes unitários de indexação `screenshots.vdf` e upload mockado.
3. **integração SteamVR** (`crates/steam-launch/src/vr.rs`)
   - detectar instalação do SteamVR (`250820`), expor botão de lançamento VR na barra superior e delegar inicialização ao runtime oficial do SteamVR sem reescrever o compositor.
   - **teste:** testes unitários de detecção e geração de comando de launch VR.

## critério de pronto
- overlay abre in-game, FPS counter respeita a posição configurada, screenshots abrem o modal pós-jogo e SteamVR dispara corretamente.
- `./scripts/ci-local.sh` verde.
