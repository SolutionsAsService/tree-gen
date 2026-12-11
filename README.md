# Tree Gen

A pixel-art tree generator, drawn by a Rust server. Pick a species, a palette and a seed; get a PNG, an SVG or a plain
JSON grid. The same URL always draws the same tree.

Part of the [SHADW gaming stack](https://github.com/SolutionsAsService/shadw-gaming-master). Built on
[Laravel for Rust](https://github.com/SolutionsAsService/laravel-rust) (Inertia, React, Tailwind).

This repository used to be a 12-sprite Flask and Pillow demo. It is now a standalone site and a small API.

## What it makes

- **Nine species:** oak, pine, palm, birch, willow, acacia, snag (dead tree), bush, saguaro.
- **Eight palettes:** Meadow, Autumn, Tropical, Frost, Dusk, Handheld, Blossom, Noir.
- **Six sizes:** 16, 24, 32, 48, 64, 96 pixels.
- Lit canopies with ordered dithering, tapered shaded trunks, optional outline and ground shadow, optional blossoms.
- Pages: **Studio** (hero grove and the generator), **Atlas** (every species by palette), **API**.

## API

Plain GET, no key, no state, cached for a day.

| Endpoint | Returns |
|---|---|
| `/api/tree.png` | one tree, transparent PNG |
| `/api/tree.svg` | the same tree as run-length SVG paths |
| `/api/tree.json` | hex grid of palette slots plus the palette, for engines |
| `/api/sheet.png` | a sheet: a species per column, variants down the rows |
| `/api/forest.png` | a wide scene: sky, ground, three depths of trees |
| `/api/catalog` | species, palettes and sizes |

Parameters: `species`, `seed`, `palette`, `size`, `scale`, `outline`, `shadow`, `dither`, `bloom` (0 to 100), `bg`
(`none`, `sky` or hex), `cols`, `rows`, `w`, `h`. Bad values fall back to defaults rather than failing. The `/api-docs`
page lists them all.

```sh
curl -o palm.png "http://127.0.0.1:8000/api/tree.png?species=palm&seed=12&palette=tropical&size=48&scale=1"
```

## Run it

Needs Rust 1.99 or newer and Node 22.18 or newer. No database.

```sh
cp .env.example .env
cargo run -- key:generate
npm ci && npm run build
cargo run --release       # http://127.0.0.1:8000
cargo test
```

`npm run dev` runs the server and Vite together for development.

## Speed

Measured on a release build in a cloud container, one request at a time: a 32 px tree at 8x about 8 ms, a 96 px willow
at 4x about 5 ms, the 160x68 forest at 8x about 5 ms (time to download, including generation).

## Notes

- Deployment on Shadw: a root `Dockerfile` runs the prebuilt static binary `bin/tree-gen` in a container (Shadw builds a
  repo with a Dockerfile with podman and takes the port from `EXPOSE`; `FROM` is fully qualified). The server reads
  `resources/views` at run time and serves `public/`, so both are copied into the image next to the binary; the earlier
  `fluid.json` function setup started the binary without `resources/` in view and answered 500 on the pages. `LARAVEL_CLOUD=1`
  makes the framework listen on `$PORT`. With no `APP_KEY` and no `.env`, the server makes a random key at start (the app
  keeps nothing in sessions), so no secret sits in the image. Production mode needs `APP_URL` to match the host, so change
  it in the `Dockerfile` if the site lives at another address.
- After changing Rust or the frontend, rebuild and commit the artifacts:

  ```sh
  npm run build
  rustup target add x86_64-unknown-linux-musl   # and install musl-tools
  cargo build --release --target x86_64-unknown-linux-musl
  cp target/x86_64-unknown-linux-musl/release/tree-gen bin/tree-gen
  ```

- Credit: work here is credited to SolutionsAsService only (see [CLAUDE.md](CLAUDE.md)).
