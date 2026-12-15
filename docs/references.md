# referências e links úteis

## projetos base e engenharia reversa
- **OpenSteamClient (branch `c#-remake`):** https://github.com/OpenSteamClient/OpenSteamClient/tree/c%23-remake
  - guia de engenharia reversa: https://github.com/OpenSteamClient/OpenSteamClient/blob/c%23-remake/docs/REVERSE_ENGINEERING.md
  - TODO da arquitetura: https://github.com/OpenSteamClient/OpenSteamClient/blob/c%23-remake/TODO.md
- **OpenSteamworks (bindings, interfaces C++ e manifests da `steamclient`):** https://github.com/OpenSteamClient/OpenSteamworks
  - manifests de versões suportadas: https://github.com/OpenSteamClient/OpenSteamworks/tree/master/Manifests
- **open-steamworks (SteamRE):** https://github.com/SteamRE/open-steamworks
- **open-steamworks (fork m4dEngi):** https://github.com/m4dEngi/open-steamworks
- **SteamTracking (mudanças em binários/interfaces da valve):** https://github.com/SteamDatabase/SteamTracking
- **Protobufs (dumps de protobufs do cliente steam):** https://github.com/SteamDatabase/Protobufs

## protocolo steam e downloads (referência alternativa)
- **SteamKit (implementação open-source do protocolo CM):** https://github.com/SteamRE/SteamKit
- **DepotDownloader (download de depots/manifests):** https://github.com/SteamRE/DepotDownloader

## ecossistema linux gaming
- **Valve Proton:** https://github.com/ValveSoftware/Proton
- **Steam Runtime (`pressure-vessel`):** https://github.com/ValveSoftware/steam-runtime
- **ProtonDB:** https://www.protondb.com/

## crates rust relevantes
- **FFI / C++ interop:** `libloading`, `cxx`, `bindgen`, `cc`
- **async / rede / serialização:** `tokio`, `reqwest`, `serde`, `prost` (protobuf)
- **formatos valve:** `keyvalues-parser` / `keyvalues-serde` (VDF/ACF)
- **GUI nativa (candidatas):** `iced`, `egui`, `gpui`, `gtk4` (`gtk4-rs`)
- **utilitários:** `qrcode`, `image` (GIF/WebP para avatares), `tracing` (logs)
