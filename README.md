# tess2-rust

[![crates.io](https://img.shields.io/crates/v/tess2-rust.svg)](https://crates.io/crates/tess2-rust)
[![docs.rs](https://docs.rs/tess2-rust/badge.svg)](https://docs.rs/tess2-rust)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Live Demo](https://img.shields.io/badge/demo-live-brightgreen)](https://larsbrubaker.github.io/tess2-rust/)

## Support the Project

tess2-rust is open-source and free to use, maintained in spare time as a labor of love. Friends James Smith and Dan Ruskin help out from time to time too.

If you find it useful, here are a few ways to help keep development going:

- **Star the repo:** Costs nothing and helps others find the project.
- **Report issues:** [Open an issue](https://github.com/larsbrubaker/tess2-rust/issues) for bugs or feature ideas.
- **Contribute:** PRs welcome — open an issue first to discuss larger changes.

A pure Rust port of [libtess2](https://github.com/memononen/libtess2) — the SGI tessellation library refactored by Mikko Mononen. This is an exact mathematical 1-to-1 port of the C library, preserving all algorithmic behavior including edge cases. Zero external dependencies. No unsafe code. WASM-compatible.

**[Try the Interactive Demo](https://larsbrubaker.github.io/tess2-rust/)** — 6 interactive pages running entirely in your browser via WebAssembly.

Crate listing: **[tess2-rust on crates.io](https://crates.io/crates/tess2-rust)**.

> Part of the [rust-apps](https://github.com/larsbrubaker/rust-apps) suite — a collection of Rust graphics and geometry libraries by Lars Brubaker.

[![tess2-rust Interactive Demo — Basic Shapes with tessellation visualization](https://raw.githubusercontent.com/larsbrubaker/tess2-rust/main/demo/src/static/tess2.png)](https://larsbrubaker.github.io/tess2-rust/)

## Features

- **Polygon Tessellation** — tessellate complex polygons into triangles, quads, or boundary contours
- **Winding Rules** — five rules (Odd, NonZero, Positive, Negative, AbsGeqTwo) for flexible fill control
- **Multiple Output Types** — triangles, connected polygons of configurable size, and boundary contours
- **Edge Flags** — per-triangle-vertex `edge_flags()` output identifying original polygon boundary edges, for analytic edge anti-aliasing (halo strips) without hardware MSAA
- **Double Precision** — coordinates and sweep predicates run in `f64` for rotation-stable topology on near-collinear geometry
- **Self-Intersecting Polygons** — handles self-intersections, overlapping contours, and degenerate geometry
- **C#/libtess2 Conformance** — 132/132 lion polygons match MatterCAD's agg-sharp `Tesselator` topologically (see `tests/conformance_vs_csharp.rs`)
- **GLU Render Order** — `render_order()` lists the triangles in the order a GLU callback tessellator with an edge-flag callback emits them (agg-sharp's `Tesselator`), numbered by GLU client index with combined vertices appended; matches the lion corner for corner and agg-sharp's recorded GLU streams (`tests/tesselator_tests.rs`)
- **No Unsafe Code** — zero `unsafe` blocks in the entire codebase
- **Zero Dependencies** — no external runtime dependencies
- **WASM-Compatible** — compiles to WebAssembly for browser-based usage

## Interactive Demo

All 6 demo pages run in-browser via WebAssembly with no server-side processing:

| Page | Description |
|------|-------------|
| **Basic Shapes** | Triangles, quads, pentagons, and concave shapes — the building blocks of tessellation |
| **Polygon with Hole** | Outer/inner contour reversal and hole detection |
| **Winding Rules** | All five rules compared on stars, bowties, nested shapes, and overlapping polygons |
| **Output Modes** | Triangles, quads, connected polygons, and boundary contours |
| **Shape Gallery** | Real-world datasets — dude, tank, spaceship, and more from poly2tri and GLU test suites |
| **Interactive Editor** | Draw your own polygons and watch them tessellate in real time |

**[Browse the demos →](https://larsbrubaker.github.io/tess2-rust/)**

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
tess2-rust = "1.0"
```

```rust
use tess2_rust::{Tessellator, WindingRule, ElementType};

let mut tess = Tessellator::new();
tess.add_contour(&[0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
tess.tessellate(WindingRule::Odd, ElementType::Polygons, 3);

let vertices = tess.vertices();
let elements = tess.elements();
```

## Winding Rules

- `Odd` — Fill regions with odd winding number (like even-odd fill)
- `NonZero` — Fill regions with non-zero winding number
- `Positive` — Fill regions with positive winding number
- `Negative` — Fill regions with negative winding number
- `AbsGeqTwo` — Fill regions with winding number >= 2 in absolute value

## Development

### Building & Testing

```bash
cargo build
cargo test
cargo clippy -- -D warnings
```

### Topology verification

Run `bash verification/check.sh --install-toolchain` on Linux or macOS.
The CI job uses the same pinned, digest-checked Verus release with
`--no-cheating`. Normal Cargo builds have no verifier dependency.

Verus checks the [production output routines](src/tess/indices.rs).
Polygon rows must fit at least three corners. Each corner writes its
vertex ID, boundary bit and optional neighbor ID without touching other
slots. The GLU renderer reverses the triangle sequence, preserving each
triangle's corner order and flags and validating the client indices.
The proofs assume successful allocation. The sweep, floating-point
coordinates and decisions about which faces to emit are tested separately.

For [half-edge links](src/mesh/links.rs), the checks cover even/odd twin
allocation below the null index, the inverse relation between origin
and face links, and restoration of every field after two low-level
splices on the same pair. A face walk returns the first closing length
or zero for a missing face, dangling link or non-closing walk. The
[winding check](src/tess/winding.rs) covers all five rules for any signed
32-bit winding number. This does not establish that the sweep calculated
the correct winding number for a given polygon.

### Running the Demo Locally

```bash
cd demo
bun install
bun run dev
```

Then open `http://localhost:3000` in your browser.

## License

SGI Free Software License B (functionally equivalent to MIT). See [LICENSE](LICENSE).

## Acknowledgments

- **Mikko Mononen** — Author of the [libtess2](https://github.com/memononen/libtess2) refactoring of the SGI code
- **SGI** — Original tessellation library from the OpenGL Sample Implementation
- Ported by **Lars Brubaker**, sponsored by **[MatterHackers](https://www.matterhackers.com)**
- Ported using **[Claude](https://claude.ai) by Anthropic**
