use crate::BookRecord;
use alexandria::Glyph1D;
use std::fs;

pub(crate) const SHELVES: [(&str, &str); 8] = [
    ("shelf_1_3d_volumes", "Shelf I: 3D Graph Volumes (D >= 2.2)"),
    ("shelf_2_nested_hierarchies", "Shelf II: Nested Directory Hierarchies"),
    ("shelf_3_reader_hotspots", "Shelf III: Reader Time-Dilation Cores"),
    ("shelf_4_hyperbolic_meshes", "Shelf IV: Hyperbolic Negative-Curvature Meshes"),
    ("shelf_5_polyhedral_crystals", "Shelf V: High-Dimension Finite Crystals"),
    ("shelf_6_recursive_grammars", "Shelf VI: Deep Recursive Grammars"),
    ("shelf_7_synthesis_crystals", "Shelf VII: Synthesis & Quenched Crystals"),
    ("shelf_8_quines_and_expanders", "Shelf VIII: Quines & Lattice Expanders"),
];

fn seed_slug(seed: &[u16]) -> String {
    if seed.len() <= 6 {
        seed.iter().map(|v| v.to_string()).collect::<Vec<_>>().join("_")
    } else {
        let head = seed.iter().take(4).map(|v| v.to_string()).collect::<Vec<_>>().join("_");
        let mut hash: u64 = 0xcbf29ce484222325;
        for &v in seed {
            hash ^= v as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{}_n{}_{:08x}", head, seed.len(), hash as u32)
    }
}

fn shelf_info(b: &BookRecord) -> (&'static str, &'static str) {
    if b.dim_d >= 2.2 {
        ("shelf_1_3d_volumes", "Shelf I: 3D Graph Volumes (D >= 2.2)")
    } else if b.nested_dirs >= 2 {
        ("shelf_2_nested_hierarchies", "Shelf II: Nested Directory Hierarchies")
    } else if b.hotspot_ratio >= 10.0 {
        ("shelf_3_reader_hotspots", "Shelf III: Reader Time-Dilation Cores")
    } else if b.kappa_f <= -1.2 {
        ("shelf_4_hyperbolic_meshes", "Shelf IV: Hyperbolic Negative-Curvature Meshes")
    } else if b.halted && b.dim_d >= 1.65 {
        ("shelf_5_polyhedral_crystals", "Shelf V: High-Dimension Finite Crystals")
    } else if b.k_star >= 5 {
        ("shelf_6_recursive_grammars", "Shelf VI: Deep Recursive Grammars")
    } else if b.halted {
        ("shelf_7_synthesis_crystals", "Shelf VII: Synthesis & Quenched Crystals")
    } else {
        ("shelf_8_quines_and_expanders", "Shelf VIII: Quines & Lattice Expanders")
    }
}

fn nearest_neighbors(target_idx: usize, books: &[BookRecord], top_k: usize) -> Vec<(usize, f64)> {
    let t = &books[target_idx];
    let mut dists: Vec<(usize, f64)> = books
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != target_idx)
        .map(|(i, b)| {
            let d = ((b.dim_d - t.dim_d) / 2.0).powi(2)
                + ((b.kappa_f - t.kappa_f) / 3.0).powi(2)
                + ((b.k_star as f64 - t.k_star as f64) / 8.0).powi(2)
                + ((b.nested_dirs as f64 - t.nested_dirs as f64) / 20.0).powi(2);
            (i, d.sqrt())
        })
        .collect();
    dists.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    dists.truncate(top_k);
    dists
}
pub fn generate_full_markdown_library(
    n1_books: &[BookRecord],
    curated_books: &[BookRecord],
    saturation_n: usize,
    _n2_unique_count: usize,
    sat_2d: usize,
    distinct_2d: &[crate::wing_sweep::HyperBookRecord],
    sat_3d: usize,
    distinct_3d: &[crate::wing_sweep::HyperBookRecord],
) {
    // Cleanly organize into Wing I (1D Scroll), Wing II (2D Folio), and Wing III (3D Codex)
    let _ = fs::remove_dir_all("library");
    let shelves = SHELVES;

    for (dir, _) in shelves {
        fs::create_dir_all(format!("library/wing_1d_scroll/{}", dir)).expect("Failed to create 1D shelf dir");
    }
    fs::create_dir_all("library/wing_2d_folio").expect("Failed to create 2D wing dir");
    fs::create_dir_all("library/wing_3d_codex").expect("Failed to create 3D wing dir");

    let mut alpha_md = String::new();
    alpha_md.push_str("# Wing I: The 1D Alphabet of Alexandria (5^5 = 3,125 Glyphs)\n\n");
    alpha_md.push_str("[← Back to Master Library Index](../../ATLAS.md)\n\n");
    alpha_md.push_str("| Glyph | `(v, g, a, o, omega)` | Single-Glyph Regime | Halted | Ticks | Len | Dim D | kappa_F |\n");
    alpha_md.push_str("|---:|---|---|---|---:|---:|---:|---:|\n");
    for b in n1_books {
        let g = b.seed[0];
        let sv = Glyph1D::decode(g);
        alpha_md.push_str(&format!(
            "| `{}` | `({},{},{},{},{})` | {} | {} | {} | {} | {:.3} | {:.3} |\n",
            g, sv.v, sv.g, sv.a, sv.o, sv.omega, b.regime, b.halted, b.ticks, b.final_len, b.dim_d, b.kappa_f
        ));
    }
    fs::write("library/wing_1d_scroll/ALPHABET.md", alpha_md).expect("Failed to write ALPHABET.md");

    for (idx, b) in curated_books.iter().enumerate() {
        let (shelf_dir, shelf_title) = shelf_info(b);
        let slug = seed_slug(&b.seed);
        let comp_ratio = b.final_len as f64 / (b.seed.len().max(1) as f64);

        let prev_link = if idx > 0 {
            let p = &curated_books[idx - 1];
            format!("[← Previous (`{:?}`)](../{}/book_{}.md)", p.seed, shelf_info(p).0, seed_slug(&p.seed))
        } else {
            "← Start of Wing I".to_string()
        };
        let next_link = if idx + 1 < curated_books.len() {
            let nx = &curated_books[idx + 1];
            format!("[Next (`{:?}`) →](../{}/book_{}.md)", nx.seed, shelf_info(nx).0, seed_slug(&nx.seed))
        } else {
            "End of Wing I →".to_string()
        };

        let mut page = String::new();
        page.push_str(&format!("# Book `{:?}`\n\n", b.seed));
        page.push_str(&format!("{} | [Master Catalog](../../../ATLAS.md) | [1D Alphabet](../ALPHABET.md) | {}\n\n", prev_link, next_link));
        page.push_str(&format!("- **Shelf / Archetype**: `{}`\n", shelf_title));
        page.push_str(&format!("- **Dynamical Regime**: `{}` (`Halted = {}`, `Ticks = {}`, `Scroll Length = {}`)\n", b.regime, b.halted, b.ticks, b.final_len));
        page.push_str(&format!("- **Generative Compression Ratio**: `{:.2}x` (`{} seed glyphs -> {} unfolded cells`, `T^-1 Exact = true`)\n", comp_ratio, b.seed.len(), b.final_len));
        page.push_str(&format!("- **Grammar & Geometry**: `k* = {}`, `L* = {}`, `C/L* = {:.2}`, `Dim D = {:.3}`, `kappa_F = {:.3}`, `Dirs = {}`, `Nested = {}`, `Hotspot = {:.1}x`\n\n",
            b.k_star, b.l_star, b.sophistication_c / (b.l_star.max(1) as f64), b.dim_d, b.kappa_f, b.dirs, b.nested_dirs, b.hotspot_ratio));

        page.push_str("## Decoded Seed Glyph Formulas\n\n");
        for &g in &b.seed {
            let sv = Glyph1D::decode(g);
            page.push_str(&format!("- **Glyph `{}`**: `(v={}, g={}, a={}, o={}, omega={})`\n", g, sv.v, sv.g, sv.a, sv.o, sv.omega));
        }

        page.push_str("\n## Terminal Scroll Preview (First 32 Glyphs)\n\n```text\n");
        let preview: Vec<u16> = b.terminal_glyphs.iter().take(32).copied().collect();
        page.push_str(&format!("{:?}{}\n```\n\n", preview, if b.final_len > 32 { " ..." } else { "" }));

        page.push_str("## Nearest Structural Neighbors\n\n");
        for (sim_idx, dist) in nearest_neighbors(idx, curated_books, 3) {
            let sb = &curated_books[sim_idx];
            page.push_str(&format!(
                "- [Book `{:?}`](../{}/book_{}.md) — `D={:.3}`, `Nested={}`, `k*={}`, `kappa_F={:.3}` (dist=`{:.3}`)\n",
                sb.seed, shelf_info(sb).0, seed_slug(&sb.seed), sb.dim_d, sb.nested_dirs, sb.k_star, sb.kappa_f, dist
            ));
        }

        page.push_str(&format!("\n## Reproduce & Inspect\n\n```powershell\ncargo run --release -- inspect {}\n```\n",
            b.seed.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")));

        fs::write(format!("library/wing_1d_scroll/{}/book_{}.md", shelf_dir, slug), page).expect("Failed to write book page");
    }

    let write_hyper_index = |path: &str, title: &str, sat_n: usize, recs: &[crate::wing_sweep::HyperBookRecord]| {
        let mut md = format!("# {} (Top 250 of {} Books up to $N^* = {}$)\n\n[← Back to Master Catalog](../../ATLAS.md)\n\n", title, recs.len(), sat_n);
        md.push_str("| Seed Cube | Seed Preview | Final Shape | Compression | Halted | k* | Dim D | kappa_F | Nested |\n|---|---|---|---:|---|---:|---:|---:|---:|\n");
        for r in recs.iter().take(250) {
            let comp = r.final_cells as f64 / (r.seed_cells.len().max(1) as f64);
            let prev: Vec<u64> = r.seed_cells.iter().take(6).copied().collect();
            md.push_str(&format!("| `{}^{}` | `{:?}...` | `{:?}` | `{:.1}x` | {} | {} | {:.3} | {:.3} | {} |\n",
                r.seed_n, r.dimension, prev, r.final_shape, comp, r.halted, r.k_star, r.dim_d, r.kappa_f, r.nested_dirs));
        }
        fs::write(path, md).expect("Failed to write hyper wing index");
    };
    write_hyper_index("library/wing_2d_folio/TOP_FOLIOS.md", "Wing II: 2D `Folio` Catalog", sat_2d, distinct_2d);
    write_hyper_index("library/wing_3d_codex/TOP_CODICES.md", "Wing III: 3D `Codex` Catalog", sat_3d, distinct_3d);

    let mut atlas = String::new();
    atlas.push_str("# The Library of Alexandria — Master Catalog\n\n");
    atlas.push_str("## Multi-Dimensional Wing Summary\n\n");
    atlas.push_str("| Wing & Dimension | Alphabet ($5^{2D+3}$) | Saturation $N^*(D)$ | Discovered Books | Wing Catalog |\n|---|---:|---:|---:|---|\n");
    atlas.push_str(&format!("| **Wing I: 1D `Scroll`** (`Book<1>`) | `3,125` | `{}` | **`{}`** *(classes)* | [`library/wing_1d_scroll/ALPHABET.md`](library/wing_1d_scroll/ALPHABET.md) |\n", saturation_n, curated_books.len()));
    atlas.push_str(&format!("| **Wing II: 2D `Folio`** (`Book<2>`) | `78,125` | `{}` | **`{}`** | [`library/wing_2d_folio/TOP_FOLIOS.md`](library/wing_2d_folio/TOP_FOLIOS.md) |\n", sat_2d, distinct_2d.len()));
    atlas.push_str(&format!("| **Wing III: 3D `Codex`** (`Book<3>`) | `1,953,125` | `{}` | **`{}`** | [`library/wing_3d_codex/TOP_CODICES.md`](library/wing_3d_codex/TOP_CODICES.md) |\n\n", sat_3d, distinct_3d.len()));

    atlas.push_str("# Wing I: 1D `Scroll` Shelves\n\n");
    for (shelf_dir, shelf_title) in shelves {
        let shelf_books: Vec<&BookRecord> = curated_books.iter().filter(|b| shelf_info(b).0 == shelf_dir).collect();
        atlas.push_str(&format!("## {} ({} Volumes)\n\n| Book Link | Regime | Len | Compression | k* | Dim D | kappa_F | Nested |\n|---|---|---:|---:|---:|---:|---:|---:|\n", shelf_title, shelf_books.len()));
        for b in shelf_books.iter().take(60) {
            let slug = seed_slug(&b.seed);
            let comp = b.final_len as f64 / (b.seed.len().max(1) as f64);
            atlas.push_str(&format!("| [`{:?}`](library/wing_1d_scroll/{}/book_{}.md) | {} | {} | `{:.1}x` | {} | {:.3} | {:.3} | {} |\n",
                b.seed, shelf_dir, slug, b.regime, b.final_len, comp, b.k_star, b.dim_d, b.kappa_f, b.nested_dirs));
        }
        atlas.push_str("\n");
    }

    fs::write("ATLAS.md", atlas).expect("Failed to write ATLAS.md");
    println!("Generated Wing-organized Library: ATLAS.md, wing_1d_scroll ({} Books), wing_2d_folio, wing_3d_codex.", curated_books.len());
}
