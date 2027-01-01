# NOVA-HUD

A client-side native HUD mod for Horizon.

## What it does

- Removes the vanilla hotbar frame and all nine slot backgrounds.
- Removes the selected-slot square.
- Draws the live hotbar item stacks directly over the game view.
- Keeps item count and durability decorations through Horizon's stack renderer.
- Adds a very subtle translucent glow under the selected item.
- Leaves every other HUD layer vanilla.

## Build

GitHub Actions builds a native `.hmod` source package against the pinned
Horizon SDK.

1. Open the **Actions** tab.
2. Select **Build NOVA-HUD**.
3. Open the latest successful run.
4. Download **NOVA-HUD-native-hmod** under Artifacts.

The artifact is `nova_hud.hmod`. It is a native source package: the Horizon
launcher compiles it for the selected game instance.

## Install

1. Download and extract `nova_hud.hmod` (it is a ZIP archive).
2. Open the extracted folder in Terminal.
3. Build it for your Horizon instance, allowing native code:

```sh
horizon-launcher native-build "/path/to/extracted/nova_hud" --instance "Your Instance" --trust-native-code
```

Only trust native mods whose source you have reviewed. Native code runs with
your user permissions.

## Development

The hook implementation is in `src/lib.rs`. It listens only to Horizon's
`gui_layer_pre` hook for the `hotbar` layer, reads the local player's menu
slots, and cancels the vanilla layer only after it has identified the hotbar
slots. It uses the public `DrawContext` stack renderer so item icons and
vanilla count/durability decorations stay intact.

The project is generated against Horizon build
`0632bb989214233e82dcd837950a521c15d97d02` in CI; the SDK itself is fetched
by the Horizon tool and is not committed.
