# NOVA-HITBOX

A client-side Horizon native mod that draws cyan 3D hitbox-style wireframes around living entities.

## Features

- Draws a 3D box around visible players, mobs and animals.
- Toggle **Enable hitboxes** in **Options → Mods → NOVA-HITBOX → Config**.
- Visual only: does not change entity collision, reach, damage, movement, packets or server state.
- No keybind required.

## Coverage

The current implementation uses Horizon's `render_living_pre` hook, which is called for living entities (players, mobs and animals) in view. It does not currently cover dropped item entities, projectiles, boats, minecarts or other non-living entities. The wireframe uses a standard-sized box rather than querying each entity's exact collision AABB.

## Build

GitHub Actions builds the native `.hmod` against the pinned Horizon SDK revision.

1. Open **Actions** in this repository.
2. Run or open **Build NOVA-HITBOX**.
3. Download the `NOVA-HITBOX-native-hmod` artifact from a successful run.

## Install

Extract the artifact and build it for your Horizon instance:

```sh
horizon-launcher native-build "/path/to/extracted/nova_hitbox" --instance "Your Instance" --trust-native-code
```

Only trust native mods whose source you have reviewed. Native code runs with your user permissions.
