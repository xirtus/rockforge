# RockForge and CaveForge

RockForge generates seeded rock, strata, formations, mineral surfaces, and weathering. CaveForge uses the same geology to carve passages into terrain, connect adjoining tiles, and dress cave entrances and interiors. The terrain supplies player collision, Causeway supplies the approach and floor deposits, and MatSynth supplies rock material detail.

[Compare the three cave entrances](gallery/README.md) · [RockForge design](source/docs/design/rockforge-build-plan.md) · [CaveForge design](source/docs/design/procedural-cave-tool-plan.md) · [Cave field guide](source/docs/design/rockforge-cave-field-guide.md)

## Use RockForge from Rust

```toml
[dependencies]
rockforge = { git = "https://github.com/xirtus/rockforge", tag = "v0.1.0" }
```

```rust
use rockforge::{RockRecipe, cook_rock_recipe, rock_recipe::RockFormation};

let recipe = RockRecipe::preset(RockFormation::BlockyGranite, 4.0, 2.0, 17);
let pieces = cook_rock_recipe(&recipe)?;
# Ok::<(), rockforge::rock_forge::RockError>(())
```

The MPL runtime provides seeded meshes, fractures, LODs, weathering channels
and a portable SDF cave mesher. Project the mesh vertices into your game's
renderer and collision representation. The terrain-bound cave authoring,
editor, and export workflow uses the Foreplay integration below.

The standalone crate adapts the rock generator and serde recipe types from
the preserved source at commit `a5b94cb`. It reuses the SDF mesher directly.
The upstream Foreplay scene serialization and editor commands stay in the
integration. Run `cargo test --locked` to verify the portable runtime.

## Foreplay integration

The project source is under [`source/`](source/). It includes the geology and material recipes, cave fields and terrain binding, Foreplay editor controls, Polyamour authoring, GLB and Three.js export, scene fixtures, and tests. The [Foreplay integration patch](integration/foreplay.patch) wires those modules into shared engine files. The assembly script uses the commit recorded in [`foreplay-base.txt`](integration/foreplay-base.txt).

From the repo root, with Git and Rust 1.95 or newer:

```sh
mkdir -p build
./scripts/assemble-foreplay.sh build/foreplay
cargo test --manifest-path build/foreplay/Cargo.toml --locked \
  -p foreplay-ir -p foreplay-terrain -p foreplay-player --lib rock
```

Build the native image gallery and regenerate the three cave scenes:

```sh
cargo run --manifest-path build/foreplay/Cargo.toml --locked \
  -p foreplay-player --example rockforge_cave_walk -- \
  build/cave-studies --studies --details --connected --fractured --capture
```

The [Ledge Pass](https://github.com/xirtus/rockforge/tree/ledge-pass) preserves the previous generator and gallery. Use the same capture command without `--fractured` to reproduce it.

The capture command uses a supported hardware graphics adapter. It writes authored and regenerated Foreplay scenes, rendered images, and a traversal receipt. Use the Foreplay editor's **RockForge** and **Cave** tools for scene authoring.

The other RockForge examples are `rockforge_lab` in `foreplay-player`, `rockforge_gallery` in `foreplay-export`, and `rockforge_preview` in `foreplay-threejs`. The lab serves the rock and mineral forms and their weathering controls at `127.0.0.1:8094`.

## Licenses

File SPDX headers and the originating Foreplay crate manifests specify the source licenses. Runtime crates use [MPL-2.0](LICENSES/MPL-2.0.txt). Editor, harness, export, and Three.js tooling use [GPL-3.0-only](LICENSES/GPL-3.0-only.txt).
