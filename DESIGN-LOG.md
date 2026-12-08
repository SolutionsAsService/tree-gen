# Design log: Tree Gen

Run: DADA, **Full** run type (redo of an existing repo), **Autonomous** mode (a tool for making art, no client or market
constraint), cost `lean`. **This run is incomplete under the contract**: no multi-agent critic panel was convened, so there
are no Panel Reports and no S2 or S3. What was done is listed honestly below; what was skipped is under Open frontier.

## Traversal Plan (condensed)
Brief: redo SolutionsAsService/tree-gen as a better, expanded, standalone pixel tree art generator site on Laravel for Rust,
added to the SHADW gaming stack. Tooling inventory: no graph or panel tooling was used; a headless browser (Playwright)
measured the pages; Python computed ΔE and contrast.
Frontier at close: see Open frontier.

## Decision Records (condensed, written after the fact)
- **M1 Replace Flask/Pillow with a Rust engine (BREAK).** The old repo drew 9 flat polygon sprites. The new engine paints
  onto a grid of palette slots with lit, dithered canopies and tapered shaded trunks, so one seed is one tree and the
  JSON grid is the same data as the PNG. Rejected: porting Pillow code (flat shapes cannot be shaded per pixel); a JS
  canvas generator (the user asked for the Rust framework and server speed).
- **M2 Hero is the product's own output (KEEP-THE-RULE, lessons 57).** The first screen is a generated grove of all nine
  species in the chosen palette, sized to a whole-number zoom so pixels stay crisp at any width. Single page tool plus an
  Atlas and an API page, because a generator is one screen but its reference material is not.
- **M3 Palette from the topic.** Ground is forest floor at night (#0d1712, #14241b, #22362a). One hue per species from the
  plant's pigment (oak #8bd450, pine #2bb3b3, palm #f2c230, birch #ece7cf, willow #4f9cff, acacia #ff9a3c, snag #c06bff,
  bush #ff5d8f, saguaro #ff5a4d); the signal colour is leaf green #8bd450. Pairing: each hue also has a name and a tile.
- **M4 Stateless, cached images.** Image routes live in the `api` group (no session cookie) with a one-day cache header.

## Measurements (final state, after the last edit to the UI)
| Claim | Procedure | Value |
|---|---|---|
| Hero complete on first screen | Playwright, `.hero-img` bounding box bottom | 1280x800: 592 px; 375x812: 308 px |
| No sideways scroll | `scrollWidth - clientWidth` | 0 at both |
| Species hues pairwise ΔE (CIE76) | Python, 9 hues | min 30.0 (palm, acacia); before the birch fix 25.2 (birch, willow) |
| Hue contrast on #0d1712 | WCAG ratio | 5.9 to 10.9, all above 3:1 |
| Image time | `curl -w %{time_total}`, release build | 5 to 8 ms |
| Tests | `cargo test` | 7 pass; clippy `-D warnings` and `cargo fmt --check` clean |
| Touch targets | Playwright over buttons, links, inputs at 375 wide | nav links were 39 px wide, fixed with `min-width: 44px`; checkbox inputs are 20 px inside 44 px labels |

## Open frontier
- No critic panel (Debord, Krug, Cairo or others) was run: **S2, S3, S5 not met, no Panel Reports, no Anchor Ledger.** To
  close: rerun with setting `full`, seats chosen with `scripts/pick_panel.py`.
- Mobile Floor checked by hand-written probes only; `check_floor.py` was not run.
- Light-mode palette not made. Shadw/Vercel static files not added: this is a Rust server, which the static-site rule
  cannot host. It deploys through `fluid.json` as a prebuilt `rust` function instead (2026-12-08); that lane was run from a
  clean checkout locally, not yet on a Shadw node.
- ΔE of palm and acacia is exactly 30.0, at the floor.
- Species variety: pine variants were too alike and were widened late; not re-viewed after the change.
