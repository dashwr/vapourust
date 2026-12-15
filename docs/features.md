# matriz de funcionalidades e prioridades — vapourust

## 1. extrema prioridade (fundação + núcleo diário)
- **setup inicial e coexistência:** detectar instalação Steam existente (ou iniciar do zero), ler `steamapps` e bibliotecas sem quebrar o cliente oficial.
- **interfaces nativas (`gpui`):** Library Home, Game Detail, Settings (com Bento), Notifications, Deck Mode (controller-first) e sistema de temas.
- **context menus:** menus de barra superior, jogo, amigo, status do usuário, storage e anexos do chat.
- **autenticação:** login por usuário/senha + Steam Guard e login por **QR code**, com sessão persistida com segurança.
- **navegador integrado ultraleve:** suporte a páginas web do Steam (`Store`, `Community`, `Profile`, `Guides`, `Support`) com sessão autenticada.
- **amigos e chat:** lista de amigos, presença, chat em abas, links, emoticons, upload de imagens/screenshots com spoiler e convites.

## 2. assim que possível (ecossistema de jogo)
- **storage:** gerenciamento de drives, visualização de espaço por categoria, mover jogos, verificar integridade e linking com `steamapps`.
- **steam cloud:** sincronização de saves antes/depois do jogo e modal de resolução de conflitos.
- **screenshots:** captura via overlay (`F12`), upload via Steamworks e modal pós-jogo para selecionar e postar capturas.
- **steam overlay:** HUD in-game (Shift+Tab), FPS counter configurável nos 4 cantos, chat/notas/conquistas rápidos.
- **steamVR:** detecção e disparo do runtime SteamVR reaproveitando os binários originais.

## 3. menor prioridade (próximo a release / MTP)
- **controller (Steam Input):** detecção, testes e configuração de controles reaproveitando/integrando com Steam Input.
- **remote play:** streaming reaproveitando o máximo possível do runtime original para garantir paridade.

## 4. omitidos até release
- **broadcasting** (omitido)
- **music** (omitido)
- **voice chats** (considerar pós-release)
- **game recording** (avaliar port pós-release; se custoso, dropar)
