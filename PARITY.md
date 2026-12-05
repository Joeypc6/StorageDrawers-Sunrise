# Storage Drawers: parity audit against the Java mod

Audited 2026-12-05 against the GTNH 1.7.10 fork of Storage Drawers (2.3.0-GTNH, commit b7113542a9), for the released
`v2.3.0-alpha.1` on Sunrise Dev 814d486. Statuses come from the code and from the in-game test
(`tests/ingame.sh`, 28/28 on 2026-11-29) and later Windows checks. Rows with no test or in-game evidence are
**Untested**. Parity = rows marked Same / all rows.

| # | Feature (Java) | Status | Notes |
|---|---|---|---|
| 1 | Full drawers 1x1 (6 woods) | Same | Placed, inserted, taken in game |
| 2 | Full drawers 1x2 (6 woods) | Untested | Same code path as 1x1/2x2 |
| 3 | Full drawers 2x2 (6 woods) | Same | Slot by hit position tested |
| 4 | Half drawers 1x2 (6 woods) | Same | Half-depth shape and insert tested |
| 5 | Half drawers 2x2 (6 woods) | Untested | |
| 6 | Compacting drawer | Same | Tiers from recipes (iron block/ingot/nugget) tested |
| 7 | Compacting tier registry (clay, snow, glowstone, bricks, quartz, melon, sandstone) | Untested | |
| 8 | Drawer controller | Same | Insert into matching drawers tested |
| 9 | Controller slave | Untested | |
| 10 | Trim (6 woods), joins the network | Untested | |
| 11 | Framing table (two blocks, screen, result) | Untested | Screen seen in game; crafting not run |
| 12 | Framing table shows its items on top | Differs | Missing in 2.3.0-alpha.1; added on the next branch, untested |
| 13 | Framed drawers (5 sizes) in their materials, placed | Untested | Drawn by the block entity |
| 14 | Framed drawer items show their materials | Engine-blocked | [sunrise#5951](https://github.com/sunrise-org/sunrise/issues/5951) |
| 15 | Framed trim | Untested | |
| 16 | Right-click insert held stack | Same | |
| 17 | Double right-click inserts the inventory's matching stacks | Same | |
| 18 | Left-click takes one, sneak takes a stack, holding repeats | Same | One and stack tested |
| 19 | Creative left-click on the front doesn't break the drawer | Untested | |
| 20 | Placement facing the player, up/down with rotation | Differs | Horizontal tested; up/down untested |
| 21 | Front rendering: items, quantify counts, status bars | Differs | Counts don't fade with distance |
| 22 | Front lit by the block in front | Same | Seen in screenshots |
| 23 | Storage upgrades II–VIII (multiplier) | Same | Iron tested |
| 24 | Upgrade overlay on the block | Same | |
| 25 | Status upgrade I/II | Untested | Bar seen, not checked against values |
| 26 | Void upgrade | Untested | |
| 27 | Creative storage / vending upgrades | Untested | |
| 28 | Redstone upgrades (combined, max, min) | Same | Max tested with a lamp |
| 29 | Downgrade upgrade | Untested | |
| 30 | Max 5 upgrades, message when full | Untested | |
| 31 | Drawer screen with upgrade slots | Same | |
| 32 | Upgrade slot rules (no removing a storage upgrade that would overflow; creative only in creative) | Untested | |
| 33 | Dragging a stack across upgrade slots | Engine-blocked | [sunrise#8000](https://github.com/sunrise-org/sunrise/issues/8000) |
| 34 | Drawer key (lock), clears a locked empty slot | Same | Lock tested |
| 35 | Concealment (shroud) key | Same | |
| 36 | Quantify key | Same | |
| 37 | Personal key | Untested | |
| 38 | Keys on the controller switch the whole network | Untested | |
| 39 | Packing tape seals; breaks with contents; unseal | Same | Seal and contents on the item tested |
| 40 | Retrim with another wood's trim | Untested | |
| 41 | Breaking drops contents and upgrades | Untested | |
| 42 | Obsidian upgrade blast resistance | Untested | |
| 43 | Hopper insert and extract | Same | |
| 44 | Controller / slave item handler for automation | Untested | |
| 45 | Save and reload keep contents | Same | |
| 46 | Tooltips (capacity, sealed contents, upgrades, keys, materials) | Untested | |
| 47 | Recipes (drawers, trim, controller, upgrades, keys, tape) | Untested | Files load; not crafted in game |
| 48 | Upgrade template recipe refuses a taped drawer | Differs | Missing in 2.3.0-alpha.1; fixed on the next branch |
| 49 | Config options (base storage, multipliers, range, drop mode, invertShift...) | Untested | |
| 50 | Ore-dictionary item conversion | Missing | 26.3 has no ore dictionary |
| 51 | Add-on wood packs (BOP, Forestry, Natura, Erebus, misc) | Missing | Those mods aren't on Sunrise |
| 52 | Integrations (NEI, Waila, MineTweaker, Thaumcraft, Refined Relocation) | Missing | |
| 53 | W guide (GuideME) | Untested | Combined build not verified on this Dev |
| 54 | Performance within budget | Differs | Client ~0.115 ms/frame, hoppers ~0.13 ms/tick |

Same: 19 of 54 rows. **Parity: 35%.** (Most of the rest is Untested, not known to differ.)
