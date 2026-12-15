# fixtures offline e sanitizadas — vapourust

este diretório armazena payloads gravados e dados sintéticos utilizados pelos testes unitários e de integração do workspace.

## 1. regra obrigatória de isolamento da API da Steam

- testes automatizados (incluindo `cargo test --workspace` e `scripts/ci-local.sh`) **nunca** fazem requisições para servidores reais da Steam (Web API, CM ou CDN).
- toda resposta de rede, autenticação, biblioteca, conquistas ou lista de amigos em testes deve vir de mocks em memória ou de arquivos locais em `tests/fixtures/`.
- nenhuma credencial real, cookie, refresh token, chave de API ou dado pessoal pode ser commitado neste diretório.

## 2. convenções de sanitização

todos os dados de conta e sociais presentes em fixtures devem seguir o padrão sanitizado do projeto:

- **usuário principal:** `dasher`
- **amigos:** `Friend 1`, `Friend 2`, ..., `Friend N`
- **SteamIDs sintéticos:** valores fictícios sequenciais na faixa `76561198000000000`+ (ex.: `76561198000000001` para `dasher`, `76561198000000002` para `Friend 1`)
- **Friend Codes sintéticos:** valores fictícios (ex.: `100000001`, `100000002`)
- **emails sintéticos:** domínio reservado `.invalid` (ex.: `dasher@example.invalid`, `friend1@example.invalid`)
- **tokens e chaves:** placeholders explícitos (ex.: `synthetic_access_token_placeholder`, `synthetic_refresh_token_placeholder`)
- **avatares:** usar avatar padrão SVG local em testes de UI; não referenciar hashes/URLs reais de usuários
- **jogos:** nomes e AppIDs reais de jogos podem ser mantidos nas fixtures de biblioteca para validação realista de catálogo e metadados, sem telemetria pessoal associada

## 3. uso nos testes

- organize fixtures por domínio conforme forem adicionadas (ex.: `auth/`, `library/`, `friends/`, `store/`).
- ao adicionar uma nova fixture JSON/TOML/binária, valide que nenhum identificador real de usuário, email ou token permaneceu no arquivo antes do commit.
