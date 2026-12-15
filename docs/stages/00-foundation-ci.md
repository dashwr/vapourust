# etapa 00 — fundação GPUI, temas, ícones e CI local

- **prioridade:** extrema
- **dependências:** nenhuma

## escopo
criar o workspace Rust, janela `gpui` Wayland/Vulkan funcional, sistema de temas, carregador de ícones Lucide + glyphs locais do Steam, e script de CI local.

## ondas paralelas

### wave 1 (paralelo: 3 agentes)
1. **workspace e app boot** (`Cargo.toml`, `crates/vapourust-app/src/main.rs`)
   - configurar workspace com todos os crates stub (`vapourust-app`, `vapourust-ui`, `vapourust-webview`, `steam-net`, `steam-local`, `steam-launch`, `steam-social`).
   - inicializar `gpui::Application` em Wayland/Vulkan com janela mínima e flag `VAPOURUST_TEST_MODE=1`.
   - **teste:** `cargo check --workspace` e abertura da janela sem panic.
2. **sistema de temas e tokens** (`crates/vapourust-ui/src/theme.rs`)
   - implementar structs de tokens semânticos conforme [design-system.md](file:///home/dasher/projects/vapourust/docs/design-system.md) (`COSMIC Dark`, `Qt6 Breeze`, `Steam Classic`) + carregamento de tema customizado via TOML.
   - **teste:** testes unitários de parsing/fallback de temas.
3. **CI local e fixtures** (`scripts/ci-local.sh`, `tests/fixtures/README.md`)
   - script executando `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` e smoke test headless.
   - **teste:** rodar `./scripts/ci-local.sh` com sucesso.

### wave 2 (paralelo: 2 agentes)
1. **biblioteca de ícones Lucide + glyphs Steam** (`crates/vapourust-ui/src/icons.rs`)
   - embutir SVGs Lucide necessários e implementar resolver em runtime para `/home/<user>/.local/share/Steam/steamui/images/` com fallback SVG.
   - **teste:** teste unitário garantindo que todo `IconId` resolve para SVG válido mesmo sem Steam instalado.
2. **logging, config dir e crash-safety** (`crates/vapourust-app/src/config.rs`)
   - isolar configs do `vapourust` em `~/.config/vapourust/` e cache em `~/.cache/vapourust/`.
   - **teste:** teste unitário em diretório temporário (`tempfile`).

## critério de pronto
- `./scripts/ci-local.sh` verde.
- binário abre janela `gpui` acelerada por GPU no Wayland exibindo tema `COSMIC Dark` e ícones Lucide.
