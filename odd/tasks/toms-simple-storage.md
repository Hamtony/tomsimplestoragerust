# Tom's Simple Storage — Horizon port

Objective: port Tom's Simple Storage (MIT, `tom5454/Toms-Storage`) to Horizon (Minecraft Java 26.3 in Rust) as a native `mod_api` mod. Branch `port/native-mod-api`; delivery via work-unit commits, PR only when the user asks. Test runner: `cargo check --offline`, `cargo test` (host-run unit tests), content validation via `cargo horizon-mod build`.

## Specs

- **S1 — Project shape.** Native mod (`#[mod_api::horizon_mod]`), manifest id `toms_storage`, `side = "both"`, `capabilities = ["registries"]`, pinned to Horizon 26.3 build `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (SDK in `.horizon/sdk`, gitignored). `cargo check --offline` and `cargo horizon-mod build` must pass.
- **S2 — Content.** Declare upstream's block and item ids unchanged under `toms_storage:*`: blocks `inventory_connector`, `storage_terminal`, `crafting_terminal`, `trim`, `painted_trim`, `open_crate`, `inventory_cable`, `inventory_cable_framed`, `inventory_cable_connector`, `inventory_cable_connector_framed`, `inventory_interface`, `inventory_proxy`, `basic_inventory_hopper`, `level_emitter`, `filing_cabinet`; items `paint_kit`, `wireless_terminal`, `adv_wireless_terminal`, `item_filter`, `polymorphic_item_filter`, `tag_item_filter`, `inventory_configurator`. Port upstream assets (blockstates, models, textures, lang) and data (loot tables, recipes, tags) into the `toms_storage` namespace. Keep MIT attribution to Tom5454.
- **S3 — Cables.** Cables use the connecting block template (`minecraft:chorus_plant`) and join each other and every storage block through a block tag; cables render the upstream multipart models unchanged.
- **S4 — Block entities.** Storage blocks own native block entity types; item slots live in the entity's saved data and are reachable through the `ITEMS` capability so vanilla hoppers and other mods can insert and extract.
- **S5 — Network.** An inventory connector discovers the storage reachable through connected cables, merges it into one item view, and supports insert, extract and capacity queries. Discovery is bounded and never scans unbounded world volume.
- **S6 — Terminal.** The storage terminal opens a mod menu + client screen showing the aggregated contents with search and sort, and extracts items by click; server and client agree on the same view.
- **S7 — Crate and hopper.** The open crate stores items with no menu, and the basic inventory hopper moves items between its facing side and the network.
- **S8 — Paint kit and trim.** Paint kit paints trims; painted trim keeps the chosen block appearance in its saved data.
- **S9 — Wireless terminal.** Wireless and advanced wireless terminals open the network's storage from a distance, within their configured range.

## Tasks

- [x] T1 — Repo conversion: replace the legacy mixin template with the native scaffold, keep git history and MIT license. S1. Route: inline. Evidence: `cargo test --offline` 9/9, `cargo horizon-mod build` built `target/horizon-mod/toms_storage.hmod`.
- [x] T2 — Content and assets: block/item declarations, menu declarations, upstream assets/data ported. S2, S3. Route: delegated (disjoint surface `assets/**`, `data/**`). Evidence: 15 block declarations, 7 items, `storage_terminal` menu, 15 loot tables, 25 recipes, upstream tags, 42 models, 15 blockstates, 101 textures, 7 locales, `assets/minecraft/atlases/gui.json`; plus the 26.3 item definitions (`assets/toms_storage/items/*.json`, 22) and the `c:` convention tags the recipes use (13 files under `data/c/tags/item/`). `cargo horizon-mod build` and `cargo horizon-mod check` exit 0.
- [ ] T3 — Network core: storage aggregation, cable traversal, connector scan, unit tests. S4, S5. Route: inline. Evidence: `src/network.rs` with 9 passing tests (`scan`, `merge`, `insert_plan`, `extract_plan`, `room`, `matches`); host glue and connector caching still pending.
- [ ] T4 — Terminal menu + screen. S6.
- [ ] T5 — Open crate and basic hopper behavior. S7.
- [ ] T6 — Paint kit / trim painting. S8.
- [ ] T7 — Wireless terminals. S9.

## Log

- **L1** (reconstructed from session summary; original text not retained verbatim): port Tom's Simple Storage to Horizon — "la versión horizon" — inside `.../tomsimplestorage`.
- **L2** (user, 2026-12-10, near-verbatim): the Horizon repository "estaba en privado durante unos días. Ahora ya debería estar accesible." Access re-verified: `horizon-rust/horizon` is public; release `sdk-f1bb66f…` exists; `cargo horizon-mod new --template native` fetched the SDK and `cargo check --offline` passed.
- **L3** (decision): route is the native `mod_api` mod, not the legacy source-mixin template. Evidence: `crates/horizon-mod-api` exists from build `f1bb66f`; the legacy template pins `ba6344a`, which predates the API; 17 blocks + 7 items + menus cannot be grafted through mixins sustainably.
- **L4** (decision): block templates. Blocks with no state use `minecraft:iron_block`. Facing machines declare their own `facing`/`pos`/`powered` state properties over `minecraft:iron_block` so upstream blockstates match exactly. Cables use `minecraft:chorus_plant` (connecting block) with the declared `facing` state for connectors and `connects_to` naming `toms_storage:cable_connectable`.
- **L5** (evidence, 2026-12-10): T1 and the network core are green: `cargo test --offline` 9/9 and `cargo horizon-mod build` produced `target/horizon-mod/toms_storage.hmod`. Engram mirror is pending: `mem_save` refused with `ambiguous_project` because the workspace root holds two git repositories (`horizon`, `tomsimplestoragerust`); this file is the source of truth until the project is disambiguated.
- **L6** (content evidence and deviations, 2026-12-10): the delegated content unit finished with `cargo horizon-mod build` and `cargo horizon-mod check` at exit 0 (338587 bytes, SHA-256 `275c123a…`), upstream copies byte-identical under `diff -r`. Deviations accepted: terminal `pos` is `center|up|down` (upstream `TerminalPos`, not left/right); `connects_to` takes the tag reference form `#toms_storage:cable_connectable`; all 7 items stack to 1 (upstream `stacksTo(1)` / `durability(100)`); `WATERLOGGED`/`ENABLED` are not declared because upstream blockstates have no variants for them. Added `assets/toms_storage/items/*.json` (22) because 26.3 reads item models only from there, and `data/c/tags/item/*.json` (13) because the upstream recipes use convention tags Horizon does not ship.
- **L7** (exception to test-first): T1/T2 are a scaffold and a passive content port; their proof is the content validator plus the network unit tests, with no runnable RED available.
