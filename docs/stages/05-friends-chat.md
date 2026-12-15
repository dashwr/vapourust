# etapa 05 — sistema de amigos e chat

- **prioridade:** extrema
- **dependências:** etapas 02 e 03

## escopo
implementar lista de amigos, presença em tempo real, notificações sociais, janela de chat em abas, emoticons, upload de imagens/screenshots com flag de spoiler e modais `Invite Friends` e `Edit Profile Name`.

## ondas paralelas

### wave 1 (paralelo: 2 agentes)
1. **estado de amigos e presença** (`crates/steam-social/src/friends.rs`)
   - sincronizar lista de amigos, status (`Online`, `Away`, `Invisible`, `In-Game`), apelidos e agrupamento por jogo; suporte a edição de nome de perfil.
   - **teste:** testes unitários com eventos CM mockados.
2. **engine de mensagens e uploads** (`crates/steam-social/src/chat.rs`)
   - histórico de mensagens por amigo/grupo, envio/recebimento em tempo real, formatação de links, compartilhamento de Trade Offer URL e upload de imagem/última screenshot com flag spoiler.
   - **teste:** testes de serialização e fila de mensagens offline.

### wave 2 (paralelo: 2 agentes)
1. **UI de Friends List e Notifications** (`crates/vapourust-ui/src/views/friends.rs`, `notifications.rs`)
   - janela Friends List + integração no Quick Access do Deck Mode + popover de Notificações + toast nativo Wayland.
   - **teste:** teste ao vivo alternando status e filtrando amigos.
2. **UI de Chat e Modais** (`crates/vapourust-ui/src/views/chat.rs`)
   - abas de chat, composer com envio/emoticons/menu de anexo/preview de upload com spoiler, modal `Invite Friends` e `Edit Profile Name`.
   - **teste:** teste ao vivo enviando mensagens e anexos entre contas/mock.

## critério de pronto
- lista de amigos, presença e chat completos funcionando em Desktop Mode e Deck Mode.
- `./scripts/ci-local.sh` verde.
