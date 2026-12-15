# vapourust — visão geral

`vapourust` é um cliente steam aberto, nativo 64-bit e escrito em rust, feito para uso pessoal e aprendizado. o foco é reescrever o máximo possível do frontend e da camada de cliente em rust, entregando paridade funcional com as features planejadas na branch `c#-remake` do `OpenSteamClient`, sem depender de tecnologias web (CEF / `steamwebhelper`).

## princípios
- **nativo e leve:** executável 64-bit em rust, sem navegador embarcado (CEF) e sem exigir bibliotecas multilib 32-bit para a interface.
- **backend pragmático:** integra-se à `steamclient.so` (linux) / `steamclient.dll` (windows) via camada FFI enxuta, preservando compatibilidade com DRM, downloads, cloud saves, proton e steamworks.
- **desenvolvimento incremental:** começar por um núcleo sólido (FFI + callbacks + CLI) antes de construir a interface gráfica completa.
- **linux-first:** prioridade para linux 64-bit (integração com proton, prefixos wine, protondb e `steam-runtime`), mantendo a porta aberta para windows.

## limitações conhecidas (herdadas da `steamclient`)
- jogos protegidos por VAC não são suportados.
- jogos que dependem de `ISteamHTMLSurface` (ex: MOTDs antigos em source engine) não são suportados sem webview.
- mudanças da valve nas interfaces internas da `steamclient.so` exigem atualização das definições de ABI/vtables.
