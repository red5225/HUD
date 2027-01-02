# Horzien HUD Upgrade

A separate native Horizon mod package with a singleplayer aim assist and a Kill Aura.

## Features

- Selects another player from the client-visible player roster.
- Uses an adjustable angular target radius around the crosshair.
- Smoothly eases the local view toward the best candidate.
- Optional auto-attack with an adjustable tick delay.
- Aim assist requires Horizon to report that this window owns the integrated server.
- Kill Aura (off by default) attacks the closest survival or adventure player. On multiplayer it runs only on servers listed in `ALLOWED_SERVERS` in `src/kill_aura.rs`. Use it only where the server owner permits it.
- Uses Horizon's normal target, attack-range, occlusion, cooldown and server validation checks. It does not attack through walls or extend reach.

The module is disabled by default. Enable it in Options → Mods → Horzien HUD Upgrade → Config.

## Build

The repository workflow builds this package separately from Horizon HUD Fixes and uploads it as the `Horzien-HUD-Upgrade-hmod` artifact.
