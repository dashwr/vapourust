# etapa 08 — Controller (Steam Input) e Remote Play

- **prioridade:** menor prioridade (MTP / pré-release)
- **dependências:** etapa 07

## escopo
suporte a controles via Steam Input (navegação nativa no Deck Mode + configuração por jogo) e Remote Play reaproveitando ao máximo o runtime original para garantir paridade sem custo desproporcional de reescrita.

## ondas paralelas

### wave 1 (paralelo: 2 agentes)
1. **Controller e Steam Input** (`crates/steam-launch/src/controller.rs`, `crates/vapourust-ui/src/views/controller.rs`)
   - leitura de gamepads (`evdev`/SDL) para navegação nativa no Deck Mode (`A/B/X/Y/L1/R1/STEAM`), tela de teste de inputs em `Settings -> Controller` e override por jogo (`Properties -> Controller`) reaproveitando perfis Steam Input locais.
   - **teste:** teste ao vivo navegando o Deck Mode inteiro com controle USB/Bluetooth.
2. **Remote Play (wrapper/reaproveitamento)** (`crates/steam-launch/src/remote_play.rs`)
   - engenharia reversa mínima / ponte com os binários e configurações originais de Remote Play (VAAPI/NVENC, qualidade de vídeo, pareamento).
   - **teste:** teste ao vivo de sessão de streaming na LAN local.

## critério de pronto
- navegação completa do Deck Mode via controle e Remote Play operacional com paridade de streaming.
- `./scripts/ci-local.sh` verde.
