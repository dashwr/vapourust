# fluxo de CI local e testes — vapourust

## 1. estratégia de branches
- `main`: sempre compilável, abrível e clicável.
- cada etapa ou onda de trabalho roda em uma branch dedicada (`feat/stage-01-shell`, `feat/stage-02-auth`, etc.).
- nenhum merge em `main` acontece sem passar pelo pipeline de **CI local** completo.

## 2. pipeline de CI local (pré-merge)
executado via script único (`./scripts/ci-local.sh` a ser criado na etapa 0):

1. **formatação e lint:**
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
2. **compilação workspace:**
   - `cargo check --workspace`
   - `cargo test --workspace` (testes unitários e de integração offline contra fixtures/mocks)
3. **validação de abertura e interatividade (smoke test):**
   - inicialização do binário em modo headless/Wayland (`VAPOURUST_TEST_MODE=1` ou compositor headless como `cage`/`weston --backend=headless-backend.so` quando disponível) verificando:
     - janela abre sem panic em < 3s
     - carregamento de tema padrão e ícones Lucide sem assets faltantes
     - smoke test de navegação básica (abrir Library, alternar para Settings, abrir Context Menu, alternar para Deck Mode)
4. **revisão visual ao vivo:**
   - o foco principal de QA de UI/UX é o teste ao vivo no desktop Wayland real, garantindo responsividade, foco de controle e paridade com [docs/mockups/index.html](file:///home/dasher/projects/vapourust/docs/mockups/index.html).

## 3. segurança com a API da Steam (obrigatório)
para evitar rate limiting, bloqueios temporários ou flags de comportamento suspeito na conta Steam:
- **testes automatizados NUNCA batem nos servidores reais da Steam.** todo teste de CI usa mocks/fixtures gravados localmente (`tests/fixtures/`).
- **rate limiter e backoff centralizados** no crate `steam-net`:
  - respeitar limites conservadores de requisição por minuto
  - backoff exponencial com jitter em respostas `429` / `5xx` / desconexões CM
  - cache local em SQLite/disco para metadados de jogos, avatares, listas de amigos e conquistas (evitar refetch em cada abertura)
- **sessão reutilizada:** reaproveitar tokens/configurações existentes de forma segura sem loops de login automático em caso de erro de autenticação.
- **testes ao vivo com conta real:** disparados manualmente pelo desenvolvedor em sessões controladas, nunca em loops de CI ou scripts de stress.
