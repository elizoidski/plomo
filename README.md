# Plomo

A cartel tower defense game. You are the jefe, the police want your bricks, and Tío Skeeter teaches you the business.

13 maps, 80 towers to unlock from card packs (pesos come from playing only, never from real money), 20 waves plus endless, bosses, UFOs, golden burros and trophies.

## Play

**In your browser: https://elizoidski.github.io/plomo/** No account and no download.

On a cheap Chromebook or an old PC, open **https://elizoidski.github.io/plomo/#ultra** or pick Ultra low under Graphics. It has its own light models and simple drawing, and loads about a quarter as much. Automatic picks it by itself on machines that cannot keep up.

On Windows: run [Plomo.exe](https://github.com/elizoidski/plomo/releases/latest). It has the whole game inside, needs no installation and no internet, and opens a window with Microsoft Edge, which Windows already has. Progress is kept in `%LOCALAPPDATA%\Plomo`.

The website is the `web/` folder, copied to the `gh-pages` branch.

## What is where

| Folder | What |
| --- | --- |
| `src/` | The game, in Rust with no dependencies: rules, towers, enemies, waves, cards, maps, camera and scene. Compiled to WebAssembly. |
| `web/` | The page around it, in JavaScript: menus, drawing with WebGL2, sound, pack opening. Also the built game and its assets. |
| `art/` | Python scripts that make every model in Blender, the textures and the pack animation. `plomo-assets.blend` has all the models. |
| `desktop/` | The Windows program: one exe with everything in `web/` inside. |
| `tests/` | Rules, balance and random-input tests. |

## Build

You need [Rust](https://rustup.rs).

```sh
rustup target add wasm32-unknown-unknown
./build.sh                                  # src/ to web/js/wasm.js (on Windows, run it in Git Bash)
cargo test --release                        # the tests
cd desktop && cargo build --release         # Plomo.exe, in desktop/target/release
```

The models only need building again when something in `art/` changes. That needs Python with `bpy` 5.3, `numpy`, `scipy` and `Pillow`:

```sh
cargo run --release --bin usage > use.json && mv use.json art/use.json
cd art
python build.py models   # all models
python build.py packs    # web/packs
python opening.py        # the pack animation
cd .. && npm install --no-save meshoptimizer && node art/lite.mjs   # the light models for Ultra low, after build.py packs
```

## Fonts

Anton and Barlow Condensed, both under the SIL Open Font License.
