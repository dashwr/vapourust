# design system — vapourust

## 1. direção visual
- **base:** steam deck mode / big picture mode (controller-first, estilo console/xbox) adaptado para navegação produtiva com mouse no desktop, com alternância nativa para `Deck Mode`.
- **acabamento:** filosofia COSMIC / Qt6 — superfícies limpas, zero gradientes, zero bordas decorativas em excesso, foco claro de alto contraste, grid de 4px.
- **framework:** `gpui` (Wayland nativo, acelerado por GPU via Vulkan).
- **temas:** obrigatórios desde a fundação via tokens semânticos (`COSMIC Dark` padrão, `Qt6 Breeze`, `Steam Classic`, mais temas customizados pelo usuário em TOML/JSON).

## 2. tokens de tema (padrão `COSMIC Dark`)
| token | valor | uso |
|---|---|---|
| `bg.window` | `#1b1e23` | fundo principal da janela |
| `bg.surface` | `#22262d` | cards, popovers, painéis |
| `bg.surface_alt` | `#272c34` | linhas de config, bento cards |
| `bg.elevated` | `#2d333d` | botões secundários, menus |
| `bg.input` | `#16191e` | campos de texto, trilhas de progresso |
| `bg.sidebar` | `#1e2228` | sidebar da biblioteca e settings |
| `bg.topbar` | `#171a1f` | barra de menu, navbar, footer |
| `text.primary` | `#e4e8ee` | títulos e labels principais |
| `text.secondary` | `#9aa4b2` | descrições e metadados |
| `text.muted` | `#6c7685` | timestamps, contadores |
| `accent` | `#2c98f0` | seleção ativa, toggles, links |
| `play.green` | `#5ba32b` | botão `PLAY` |
| `status.online` | `#57cbde` | amigo/usuário online |
| `status.ingame` | `#90ba3c` | amigo em jogo |
| `danger` | `#d64545` | ações destrutivas e fechar janela |

## 3. tipografia e espaçamento
- **fonte:** fonte de sistema nativa do desktop Linux (`system-ui` / `Noto Sans` / `Ubuntu`). proibido usar fontes clichê de IA (`Inter`, `JetBrains Mono` como padrão de UI).
- **escala:** `11px` (metadados/caps), `12px` (controles/menus), `13px` (corpo padrão), `15px` (títulos de shelf), `20px` (títulos de página de settings), `32px` (hero de jogo).
- **grid:** múltiplos de `4px` (`4, 8, 12, 16, 20, 24, 28`).
- **raios:** `4px` (botões/inputs), `6px` (cards/menus), `8px` (janelas/modais), `18px-20px` (pills de deck mode e drives).

## 4. ícones e assets
- **zero emojis e zero símbolos unicode** em toda a UI e nos mockups.
- **UI geral:** pacote **Lucide** em SVG (stroke `1.75`, viewBox `24x24`), alternando entre vazado (navegação/ações neutras) e preenchido (`play`, `bell` ativo, `megaphone` ativo, `send`).
- **glyphs de controle e ícones específicos do Steam:** carregados em runtime da instalação local do Steam (`/home/<user>/.local/share/Steam/steamui/images/` e `tenfoot/`) sem redistribuir assets proprietários no repositório, com fallback SVG limpo para instalações do zero.

## 5. padrões de layout
- **desktop mode:** barra de menu superior + navbar (`STORE`, `LIBRARY`, `COMMUNITY`, `<USER>`) + sidebar de 260px + área principal (Home / Game Detail / WebView leve) + barra de status inferior.
- **deck mode:** fullscreen controller-first com barra superior minimalista, foco branco de alto contraste (`2px`), pills `L1`/`R1`, drawer esquerdo (`STEAM MENU`), drawer direito (`Quick Access`: Notifications, Friends, Quick Settings, Performance) e barra inferior de hints (`STEAM MENU`, `... QUICK ACCESS`, `A SELECT`, `B BACK`).
- **settings com bento:** evitar listas monótonas de texto+botão quando houver impacto visual; usar **bento grid** de 2 colunas para agrupar status e previews reais (card de perfil + Steam Guard em `Account`, swatches clicáveis em `Interface`, mini-monitor de 4 cantos para FPS em `In Game`, drive pills horizontais + barra segmentada em `Storage`).

## 6. regras para mockups e telas de teste
- mockups residem em [docs/mockups/](file:///home/dasher/projects/vapourust/docs/mockups/) em HTML/CSS/JS puro, sem frameworks pesados, para edição rápida antes de portar para `gpui`.
- toda ação de UI nativa deve ser clicável/funcional no mockup; rotas web do Steam (`Store`, `Community`, `Guides`, `Support`) param no placeholder do WebView leve.
- dados sempre sanitizados: usuário `dasher`, amigos `Friend 1..N`, avatar padrão Steam em SVG, IDs/emails fictícios, jogos reais mantidos.
- referências visuais arquivadas em [docs/refs/](file:///home/dasher/projects/vapourust/docs/refs/) (`01` a `82`).

## 7. paridade visual prioritária (ajustes obrigatórios na etapa 03 / refinamento)
os mockups atuais são referência estrutural crua; na implementação final em `gpui` (e nos próximos refinamentos), os controles abaixo devem seguir fielmente o comportamento visual do cliente oficial:
- **Account:** header com avatar + status + `View Profile`, seguido de **3 tiles bento horizontais** (`Add Funds`, `Privacy Settings`, `Account Details` com ícone grande centralizado + subtítulo) e linhas abaixo para `Friend Code`, `Email Address` e `VAC Status`.
- **Friends & Chat:**
  - toggle `Append nicknames to friends' names` com preview inline real do avatar padrão + `Example Friend (Nickname)` + `Online`.
  - `Chat Font Size` usando **segmented control** horizontal de 3 opções (`Small` | `Default` | `Large`), não dropdown.
- **Security:** seção `Steam Guard` com ícone de escudo verde e data de ativação, mais `Backup Steam Guard Codes` e `Deauthorize All Devices`.
- **Accessibility:** `UI Scale` usando **slider horizontal contínuo** com indicador de padrão e labels `SMALLER TEXT` / `LARGER TEXT`, não dropdown.
