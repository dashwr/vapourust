# etapa 01 — coexistência e biblioteca local

- **prioridade:** extrema
- **dependências:** etapa 00

## escopo
permitir que `vapourust` funcione como cliente Steam alternativo aproveitando instalações pré-existentes do Steam oficial (ou iniciando do zero) sem corromper arquivos compartilhados.

## ondas paralelas

### wave 1 (paralelo: 3 agentes)
1. **detecção de instalação Steam e setup inicial** (`crates/steam-local/src/discovery.rs`)
   - localizar `~/.local/share/Steam`, `~/.steam/steam` ou pasta customizada; suportar fluxo "iniciar do zero" criando estrutura mínima compatível.
   - **teste:** testes com fixtures de diretórios existentes e vazios.
2. **parser/writer VDF e ACF atômico** (`crates/steam-local/src/vdf.rs`)
   - ler e escrever `libraryfolders.vdf`, `appmanifest_*.acf`, `localconfig.vdf` e `shortcuts.vdf` usando escrita atômica (`tmp` + `rename`) preservando chaves desconhecidas do cliente oficial.
   - **teste:** round-trip tests com fixtures reais sanitizados (garantir zero perda de campos).
3. **scanner de Proton e Steam Linux Runtime** (`crates/steam-local/src/compat.rs`)
   - detectar instalações oficiais de Proton e ferramentas customizadas em `compatibilitytools.d/` (ex: `proton-cachyos`, `GE-Proton`).
   - **teste:** testes unitários com `compatibilitytools.d` simulado.

### wave 2 (paralelo: 2 agentes)
1. **índice local de biblioteca** (`crates/steam-local/src/library.rs`)
   - consolidar jogos instalados, categorias/coleções, favoritos, tamanho em disco e última execução.
   - **teste:** teste de integração lendo 2 drives simulados + 10 manifests.
2. **file watcher de coexistência** (`crates/steam-local/src/watcher.rs`)
   - observar mudanças externas (caso o cliente Steam oficial altere manifests ou configs) e recarregar estado sem sobrescrever.
   - **teste:** teste modificando `appmanifest` em runtime e validando evento de atualização.

## critério de pronto
- `vapourust` lista corretamente todos os jogos instalados do Steam local sem alterar nenhum arquivo original.
- `./scripts/ci-local.sh` verde.
