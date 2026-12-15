# etapa 03 — interfaces nativas (`gpui`), context menus e Deck Mode

- **prioridade:** extrema
- **dependências:** etapas 01 e 02

## escopo
portar fielmente os mockups validados em [docs/mockups/index.html](file:///home/dasher/projects/vapourust/docs/mockups/index.html) para `gpui`, cobrindo Desktop Mode, Deck Mode (controller-first), Settings com Bento e todos os Context Menus.

## ondas paralelas

### wave 1 (paralelo: 3 agentes)
1. **componentes base e Bento** (`crates/vapourust-ui/src/components/`)
   - botões, toggles, selects, search box, avatar padrão SVG, bento cards, drive pills, barra segmentada e modais.
   - **teste:** testes de renderização/layout e verificação de foco.
2. **sistema de Context Menus** (`crates/vapourust-ui/src/menus.rs`)
   - menus `Steam`, `View`, `Friends`, `Games`, `Help`, `User Status`, `Game Context Menu` (com submenus `Add to`, `Remove from`, `Manage`) e menu de anexos.
   - **teste:** smoke test abrindo/fechando e disparando ações de cada menu.
3. **motor de foco controller-first** (`crates/vapourust-ui/src/focus_nav.rs`)
   - navegação espacial D-pad/setas, `L1`/`R1`, `A`/`B` (Enter/Esc) e anel de foco de alto contraste para o Deck Mode.
   - **teste:** testes unitários de navegação em grid e listas.

### wave 2 (paralelo: 3 agentes)
1. **Library Home e Game Detail** (`crates/vapourust-ui/src/views/library.rs`, `game_detail.rs`)
   - sidebar com filtros/busca, shelves (`What's New`, `Recent Games`, `Play Next`), página de detalhe do jogo (hero, action bar, subnav limpa, review modal, achievements modal, notas).
   - **teste:** teste ao vivo navegando entre Home e Game Detail com dados da etapa 01.
2. **Settings completo com Bento** (`crates/vapourust-ui/src/views/settings.rs`)
   - todas as seções ativas (omitindo Broadcast, Voice, Music e Game Recording), incluindo Bento em `Account`, `Interface` (seletor visual de temas ao vivo), `In Game` (mini-monitor FPS 4 cantos) e `Storage` (drive pills).
   - **teste:** troca de tema ao vivo e persistência de preferências.
3. **Deck Mode e Drawers** (`crates/vapourust-ui/src/views/deck_mode.rs`)
   - tela Home e Library `L1`/`R1`, drawer esquerdo `STEAM MENU`, drawer direito `Quick Access` (`Notifications`, `Friends`, `Quick Settings`, `Performance`) e barra inferior de hints.
   - **teste:** alternância Desktop <-> Deck Mode e navegação completa sem mouse.

## critério de pronto
- paridade visual com [docs/mockups/index.html](file:///home/dasher/projects/vapourust/docs/mockups/index.html) em Wayland/GPU.
- `./scripts/ci-local.sh` verde.
