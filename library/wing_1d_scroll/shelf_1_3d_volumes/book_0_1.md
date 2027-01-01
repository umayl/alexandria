# Book `[0, 1]`

[← Previous (`[10, 0]`)](../shelf_1_3d_volumes/book_10_0.md) | [Master Catalog](../../../ATLAS.md) | [1D Alphabet](../ALPHABET.md) | [Next (`[335, 2745]`) →](../shelf_1_3d_volumes/book_335_2745.md)

- **Shelf / Archetype**: `Shelf I: 3D Graph Volumes (D >= 2.2)`
- **Dynamical Regime**: `Heterogeneous-Expander` (`Halted = false`, `Ticks = 256`, `Scroll Length = 257`)
- **Generative Compression Ratio**: `128.50x` (`2 seed glyphs -> 257 unfolded cells`, `T^-1 Exact = true`)
- **Grammar & Geometry**: `k* = 7`, `L* = 3`, `C/L* = 5.13`, `Dim D = 2.494`, `kappa_F = -3.969`, `Dirs = 254`, `Nested = 0`, `Hotspot = 256.0x`

## Decoded Seed Glyph Formulas

- **Glyph `0`**: `(v=0, g=0, a=0, o=0, omega=0)`
- **Glyph `1`**: `(v=1, g=0, a=0, o=0, omega=0)`

## Terminal Scroll Preview (First 32 Glyphs)

```text
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] ...
```

## Nearest Structural Neighbors

- [Book `[10, 0]`](../shelf_1_3d_volumes/book_10_0.md) — `D=2.494`, `Nested=0`, `k*=7`, `kappa_F=-3.969` (dist=`0.000`)
- [Book `[360, 85]`](../shelf_1_3d_volumes/book_360_85.md) — `D=2.494`, `Nested=0`, `k*=7`, `kappa_F=-3.965` (dist=`0.001`)
- [Book `[335, 2745]`](../shelf_1_3d_volumes/book_335_2745.md) — `D=2.495`, `Nested=0`, `k*=7`, `kappa_F=-3.965` (dist=`0.001`)

## Reproduce & Inspect

```powershell
cargo run --release -- inspect 0 1
```
