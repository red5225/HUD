# NOVA-HUD — Resource Counter

A client-side native Horizon mod that totals selected items in your inventory and displays a warning panel when any tracked item falls below its configured minimum.

## Features

- Counts matching stacks across the player's hotbar, main inventory, armour slots and offhand.
- Sums every matching stack; it does not just read the selected hotbar slot.
- Tracks vanilla items and items added by other installed mods.
- Shows a compact HUD panel only while resources are below their minimum by default.
- Optional always-on counter mode, configurable screen corner and visible row count.
- Editable resource rules in-game under **Options → Mods → NOVA-HUD → Config**.

## Configure it in-game

Open **Options → Mods → NOVA-HUD → Config** and edit **Tracked resources**. Each row uses:

```text
minecraft:totem_of_undying=1
minecraft:obsidian=64
minecraft:cooked_beef=16
```

The format is `namespace:item_id=minimum`. The list supports up to 64 rows. Add or remove rows in the settings page to watch any item you can hold in your inventory: blocks, food, tools, potions, totems, items from other mods, and more.

Starter rules include totems, golden apples, ender pearls, obsidian, cobwebs, cooked beef, golden carrots and end crystals. Change or remove any of them.

Turn on **Show all tracked items** to keep the configured counters visible even when they are above their minimum. Otherwise, the panel appears only when at least one tracked item is low. You can also choose its corner and how many rows to show.

## Counting rules

Counts include the player's 36 normal inventory/hotbar slots, four armour slots and offhand. Items stored in chests, shulkers, ender chests, containers or placed in the world are not part of the player's inventory count.

An invalid or unavailable item id is skipped; it does not trigger a false zero-count warning. Use the item's registry id, for example `minecraft:diamond` or `some_mod:custom_item`.

## Build

GitHub Actions builds a native `.hmod` source package against the exact Horizon source revision pinned in `.github/workflows/build.yml`.

1. Open the repository's **Actions** tab.
2. Select **Build NOVA-HUD Resource Counter**.
3. Open the latest successful run.
4. Download **NOVA-RESOURCE-COUNTER-native-hmod** under Artifacts.

## Install

1. Download and extract the `.hmod` artifact (it is a ZIP archive).
2. Open the extracted source package folder in Terminal.
3. Build it for your Horizon instance, allowing native code:

```sh
horizon-launcher native-build "/path/to/extracted/nova_hud" --instance "Your Instance" --trust-native-code
```

Only trust native mods whose source you have reviewed. Native code runs with your user permissions.

## Source

The inventory read and GUI overlay are in `src/lib.rs`. Resource thresholds use Horizon's documented text-list setting API; the game itself supplies the in-game add/remove editor in Options → Mods. Inventory values are read through Horizon's typed player-menu slot layout, without modifying items or sending packets.
