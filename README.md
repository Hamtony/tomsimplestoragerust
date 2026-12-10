# Tom's Simple Storage — Horizon port

A native [Horizon](https://github.com/horizon-rust/horizon) mod (Minecraft: Java Edition 26.3,
rewritten in Rust) porting **Tom's Simple Storage** by Tom5454: cables, an aggregated item
network, terminals, crates, hoppers and filters.

- Upstream: <https://github.com/tom5454/Toms-Storage> (MIT).
- This port keeps upstream's block, item and texture identities (`toms_storage:*`) and is
  distributed under the same MIT license; see [`LICENSE`](LICENSE).
- Target: Horizon `26.3`, native mod API `0.2`, build `f1bb66f` (`[native]` in
  [`horizon-mod.toml`](horizon-mod.toml)).

## What is ported so far

The port moves in reviewable slices; the running plan and evidence live in
[`odd/tasks/toms-simple-storage.md`](odd/tasks/toms-simple-storage.md).

| Area | State |
|---|---|
| Native project, manifest, pin | done |
| Blocks, items, assets, recipes, loot, tags | in progress |
| Network core (cable traversal, aggregation, move plans) | done, unit-tested |
| Terminal menu and screen | pending |
| Open crate, hopper, level emitter behaviour | pending |
| Paint kit, wireless terminals | pending |

`src/network.rs` is the pure half of the network: it walks cable positions, merges what the
network holds, and plans insert/extract across slots. It takes world answers as closures, so
it is tested without a running game.

## Build

```sh
cargo horizon-mod build        # packs target/horizon-mod/toms_storage.hmod (validates content)
cargo test                     # the network rules
horizon-launcher native-build . --trust-native-code   # compile the Rust half against Horizon
```

`cargo horizon-mod` fetches the pinned SDK into `.horizon/sdk/` on first use (gitignored).

## Layout

```
assets/toms_storage/     models, blockstates, textures, lang (from upstream)
data/toms_storage/       horizon content declarations, recipes, loot tables, tags
src/lib.rs               mod registration
src/network.rs           cable scan, aggregation and move plans (unit-tested)
```
