# vapourust — visão geral

`vapourust` é um cliente Steam nativo 64-bit em Rust para Linux, projetado como um **steam+**: mantém paridade funcional com o cliente oficial (sem remover funções essenciais por conveniência), substitui a shell pesada baseada em Chromium/CEF por interface nativa acelerada por GPU, e adiciona temas e acabamento moderno inspirado em Steam Deck Mode + COSMIC/Qt6.

## princípios inegociáveis
- **Wayland nativo e acelerado por GPU:** construído com `gpui` (Vulkan/Wayland).
- **coexistência segura com o Steam oficial:** aproveita `steamapps`, manifests, bibliotecas e configs pré-existentes do cliente oficial, continuando íntegro caso o cliente oficial seja aberto ou sobrescreva arquivos.
- **temas desde a base:** `COSMIC Dark`, `Qt6 Breeze`, `Steam Classic` e temas customizados.
- **híbrido desktop + deck mode:** cliente desktop produtivo com mouse herdando a linguagem visual limpa do Deck Mode, mais modo `Deck Mode` (Big Picture) 100% controller-first estilo console/Xbox.
- **navegador integrado ultraleve:** webview enxuto com contexto de sessão Steam apenas para páginas web (`Store`, `Community`, `Profile`, `Guides`, `Support`).
- **reaproveitamento pragmático:** onde reescrever gera custo desproporcional com paridade parcial (SteamVR, Remote Play, Steam Input, runtime Proton), reaproveitar os binários/fluxos originais.
- **segurança com a API da Steam:** cache local agressivo, rate limiting centralizado e zero chamadas reais em CI.
