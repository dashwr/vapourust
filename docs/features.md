# escopo de funcionalidades

checklist baseada nas funcionalidades planejadas na branch `c#-remake` do `OpenSteamClient`, organizada por fases de implementação.

## fase 0 — fundação e FFI
- [ ] setup do cargo workspace (`vapourust-sys`, `vapourust-core`, `vapourust-cli`)
- [ ] carregamento dinâmico de `steamclient.so` (`CreateInterface`)
- [ ] sistema de callbacks (`Steam_BGetCallback`) sem alto uso de CPU
- [ ] sistema de callresults (resultados assíncronos não-callback)
- [ ] parser/escritor VDF para configurações e `appmanifest_*.acf`

## fase 1 — autenticação e CLI mínima
- [ ] login com usuário/senha + 2FA
- [ ] login via QR code
- [ ] persistência de sessão / auto-login
- [ ] listar jogos da conta e jogos instalados localmente
- [ ] lançar jogo nativo ou via proton a partir da CLI

## fase 2 — biblioteca, downloads e configurações
- [ ] handler do protocolo `steam://`
- [ ] startup wizard (configurações iniciais e vinculação de `steamapps`)
- [ ] gerenciamento de pastas de biblioteca (`libraryfolders.vdf`)
- [ ] lista de jogos performática com barra de busca e menu de contexto
- [ ] visualização focada do jogo (artes, artes customizadas, botões rápidos, notícias/patch notes)
- [ ] coleções com edição local e sincronização com a nuvem
- [ ] página de downloads (fila, reordenar, cancelar, limite de velocidade, botão "baixar todas as atualizações")
- [ ] configurações por jogo:
  - [ ] opções de lançamento (linha de comando, padrão, customizadas)
  - [ ] idioma
  - [ ] seleção de beta branch
  - [ ] configurações de compatibilidade/proton

## fase 3 — social, cloud, achievements e workshop
- [ ] lista de amigos (ordenação online/em jogo/offline, cores por status, timer "offline há", rich presence, avatares, avatares animados, molduras, miniprofiles)
- [ ] alteração de nome de persona e foto de perfil
- [ ] chats e convites (incluindo entrar no jogo do amigo)
- [ ] achievements
- [ ] steam cloud (sincronização, espaço usado, resolução de conflitos e filebrowser)
- [ ] family sharing
- [ ] workshop / mods (tamanho instalado, listar itens, desinscrever, ativar/desativar sem desinscrever, ordem de carga)

## fase 4 — ferramentas avançadas e linux QOL
- [ ] depot browser (baixar depots extras e arquivos individuais)
- [ ] build history browser (consultar histórico e travar build específica)
- [ ] integração com protondb
- [ ] ferramentas de compatibilidade linux:
  - [ ] baixar compat tools (ex: GE-Proton)
  - [ ] rodar `.exe` arbitrário dentro do prefixo do jogo
  - [ ] abrir `winecfg` / `winetricks` / `protontricks` para o jogo
  - [ ] ajustar preferências de compatibilidade (ex: `forcelgaddr`) pela UI
- [ ] overlay em jogo (opcional / fase tardia)
- [ ] suporte a windows (opcional / fase tardia)
