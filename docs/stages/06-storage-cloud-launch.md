# etapa 06 — storage, execução (nativo/Proton) e Steam Cloud

- **prioridade:** alta (assim que possível)
- **dependências:** etapas 01 e 03

## escopo
gerenciamento completo de discos/bibliotecas (`steamapps`), lançamento de jogos nativos Linux e via Proton/SLR, e sincronização de saves via Steam Cloud com resolução de conflitos.

## ondas paralelas

### wave 1 (paralelo: 3 agentes)
1. **gerenciador de Storage** (`crates/steam-local/src/storage.rs`)
   - cálculo real de uso por categoria (`Games`, `DLC`, `Workshop`, `Shaders`, `Other`), adicionar drive (`libraryfolders.vdf`), mover jogo entre drives com progresso e verificar integridade de arquivos.
   - **teste:** testes em diretórios temporários movendo jogo simulado e validando integridade.
2. **launcher nativo e Proton** (`crates/steam-launch/src/runner.rs`)
   - construir ambiente `STEAM_COMPAT_DATA_PATH`, `STEAM_COMPAT_CLIENT_INSTALL_PATH`, opções de lançamento customizadas, seleção de Proton global e por jogo (`Properties -> Compatibility`).
   - **teste:** testes unitários validando env vars e argumentos gerados para jogo nativo e jogo Proton.
3. **Steam Cloud sync e conflitos** (`crates/steam-launch/src/cloud.rs`)
   - download/upload de saves pré e pós-execução com detecção de divergência de timestamps/hashes e emissão de evento para modal de resolução (`Local` vs `Cloud`).
   - **teste:** testes com fixtures de conflito de save.

### wave 2 (paralelo: 1 agente)
1. **integração UI Storage, Play/Stop e modal de conflito Cloud** (`crates/vapourust-ui/src/views/storage_bind.rs`)
   - conectar botões `PLAY`/`STOP`, barra de progresso de movimentação no Storage e modal de resolução de conflito Steam Cloud.
   - **teste:** teste ao vivo lançando um jogo nativo e um jogo via Proton.

## critério de pronto
- jogos abrem e fecham corretamente com rastreamento de tempo jogado, Storage gerencia drives reais e Steam Cloud sincroniza sem perda de saves.
- `./scripts/ci-local.sh` verde.
