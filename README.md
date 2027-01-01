**Author:** Oladapo Oyelaja  
**Date:** 31 December 2026

# Alexandria

> *"God does not play dice with the universe."* — After Albert Einstein, [letter to Max Born](https://physicstoday.aip.org/letters/albert-einstein-to-max-born-1) (4 December 1926)

Determinism fixes what follows from an initial state. It does not tell us how much of the past remains available to shape what follows, or whether the resulting behavior must repeat.

Alexandria examines that distinction in a system that never overwrites its own history. Ordinarily, a cell changes by replacing one value with another. Here, a failed comparison inserts new material instead: the old cells move, but their glyphs survive. Each glyph carries both a value and an instruction, and a single reader decides what happens next.

Keeping everything, however, is not the same as being able to use everything. On a one-dimensional tape, the reader advances at least as fast as the tape grows. The part still capable of affecting the next decision stays bounded for each finite seed. Give the same reader a grid, and inserting a column changes the width of *every* row. The next flat address can now fall back into a row already crossed. The past has not been overwritten, but the geometry has changed how the reader meets it.

That is **Alexandria**: a deterministic rewriting system for studying the relationship between preserved structure, dimensionality and computation. Its executions can be reversed using the resulting state and an ordered splice log. The Rust implementation explores the system; the Lean proofs establish specific properties of mathematical models of its rules.

The distinction appears in a single bit: the parity of the glyph read before its instruction runs. In one dimension, every finite seed either halts or eventually repeats its read stream. In two, the following four-glyph seed runs forever and reads an odd-valued glyph precisely at ticks $4,9,16,25,\ldots$:

```text
  34   895
6436    34
```

The marker is read at tick 4 and inserts a column. At tick 5, the reader's flat address has increased, but its row has moved backwards; it meets a trigger that shifts the marker down. The same interaction recurs at the next square. The [construction](#ivb-square-number-sequence) derives the sequence rather than supplying it to the engine.

This is a separation between the *read streams* of these models, not a proof of universal computation. A separate [3D seed](#ive-codex-and-higher-dimensional-embeddings) grows its logical volume cubically, attaining the optimal leading constant for its initial side-length sum. The [1D census](#iii-exhaustive-1d-census) classifies all **9,768,750** one- and two-glyph seeds, while the [Rust experiment](examples/folio_squares.rs) checks the square stream for **1,000,000 reads** in both 2D and 3D. The formal models, the engine and the sampled catalog are related, but they are not interchangeable evidence.

<details>
<summary><strong>Browse the library</strong> · Scrolls, Folios and Codices</summary>

[Master catalog](ATLAS.md) · [1D alphabet](library/wing_1d_scroll/ALPHABET.md)

**Three Scrolls, three outcomes.** Open a seed for its decoded instructions, tape preview and neighboring Books.

| Seed | First glyphs on the resulting tape | Shelf |
|---|---|---|
| [`110`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_110.md) | `221, 110` · halts | [Synthesis crystals](library/wing_1d_scroll/shelf_7_synthesis_crystals/) |
| [`114`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114.md) | `229, 344, 459, …` · repeats pairs | [Graph volumes](library/wing_1d_scroll/shelf_1_3d_volumes/) |
| [`120`](library/wing_1d_scroll/shelf_3_reader_hotspots/book_120.md) | `241, 362, 483, …` · visits all 3,125 glyphs | [Reader hotspots](library/wing_1d_scroll/shelf_3_reader_hotspots/) |

Start at [`114`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114.md) and follow **Next** through the Scrolls. The Atlas samples each shelf. The Folio and Codex catalogs each show 250 runs, with seed previews and final shapes.

<!-- library-index:start -->
<details>
<summary>Wing I · 1255 Scrolls</summary>

Seeds are ordered numerically within each shelf.

<details>
<summary>Shelf I: 3D Graph Volumes (D &gt;= 2.2) · 1241 books</summary>

<details>
<summary>Books 1–100 · [0, 1] to [0, 376, 2786, 2036]</summary>

[`[0, 1]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_1.md) · [`[0, 124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_124.md) · [`[0, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_126.md) · [`[0, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_229.md) · [`[0, 229, 18]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_229_18.md) · [`[0, 229, 1485]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_229_1485.md) · [`[0, 249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249.md) · [`[0, 249, 443]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_443.md)

[`[0, 249, 1168]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_1168.md) · [`[0, 249, 1403]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_1403.md) · [`[0, 249, 1543]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_1543.md) · [`[0, 249, 1821]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_1821.md) · [`[0, 249, 2128]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2128.md) · [`[0, 249, 2220]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2220.md) · [`[0, 249, 2531]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2531.md) · [`[0, 249, 2535]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2535.md)

[`[0, 249, 2695]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2695.md) · [`[0, 249, 2810]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2810.md) · [`[0, 249, 2904]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_249_2904.md) · [`[0, 251, 299, 2936]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_299_2936.md) · [`[0, 251, 663]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_663.md) · [`[0, 251, 761]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_761.md) · [`[0, 251, 1545]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_1545.md) · [`[0, 251, 1836]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_1836.md)

[`[0, 251, 2030]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_2030.md) · [`[0, 251, 2102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_2102.md) · [`[0, 251, 2894]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_2894.md) · [`[0, 251, 2894, 1536]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_251_2894_1536.md) · [`[0, 252, 2412, 2412]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_252_2412_2412.md) · [`[0, 253, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_253_2995.md) · [`[0, 268, 1495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_268_1495.md) · [`[0, 268, 2163, 2163]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_268_2163_2163.md)

[`[0, 271, 727]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_271_727.md) · [`[0, 296, 886, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_296_886_0.md) · [`[0, 301, 2045]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_301_2045.md) · [`[0, 335, 235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_335_235.md) · [`[0, 335, 2360]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_335_2360.md) · [`[0, 345, 26]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_345_26.md) · [`[0, 345, 185]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_345_185.md) · [`[0, 354, 2947]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_354_2947.md)

[`[0, 373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373.md) · [`[0, 373, 288]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373_288.md) · [`[0, 373, 800]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373_800.md) · [`[0, 373, 1476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373_1476.md) · [`[0, 373, 1906]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373_1906.md) · [`[0, 373, 2145]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373_2145.md) · [`[0, 373, 3032]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_373_3032.md) · [`[0, 374, 101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_101.md)

[`[0, 374, 531]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_531.md) · [`[0, 374, 795]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_795.md) · [`[0, 374, 1128]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_1128.md) · [`[0, 374, 1249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_1249.md) · [`[0, 374, 1422]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_1422.md) · [`[0, 374, 1750]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_1750.md) · [`[0, 374, 1764]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_1764.md) · [`[0, 374, 2168]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_2168.md)

[`[0, 374, 2256]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_2256.md) · [`[0, 374, 2639]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_374_2639.md) · [`[0, 376, 272, 951]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_272_951.md) · [`[0, 376, 272, 1420]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_272_1420.md) · [`[0, 376, 272, 2156]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_272_2156.md) · [`[0, 376, 286, 136]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_286_136.md) · [`[0, 376, 286, 697]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_286_697.md) · [`[0, 376, 286, 2761]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_286_2761.md)

[`[0, 376, 1049, 880]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1049_880.md) · [`[0, 376, 1049, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1049_2620.md) · [`[0, 376, 1528, 1588]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1528_1588.md) · [`[0, 376, 1767, 575]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1767_575.md) · [`[0, 376, 1767, 895]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1767_895.md) · [`[0, 376, 1786, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_245.md) · [`[0, 376, 1786, 395]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_395.md) · [`[0, 376, 1786, 436]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_436.md)

[`[0, 376, 1786, 917]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_917.md) · [`[0, 376, 1786, 1095]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_1095.md) · [`[0, 376, 1786, 1110]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_1110.md) · [`[0, 376, 1786, 1336]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_1336.md) · [`[0, 376, 1786, 1704]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_1704.md) · [`[0, 376, 1786, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_1870.md) · [`[0, 376, 1786, 1945]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_1945.md) · [`[0, 376, 1786, 2080]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2080.md)

[`[0, 376, 1786, 2370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2370.md) · [`[0, 376, 1786, 2419]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2419.md) · [`[0, 376, 1786, 2419, 1845]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2419_1845.md) · [`[0, 376, 1786, 2622]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2622.md) · [`[0, 376, 1786, 2661]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2661.md) · [`[0, 376, 1786, 2790]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2790.md) · [`[0, 376, 1786, 2820]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2820.md) · [`[0, 376, 1786, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_2995.md)

[`[0, 376, 1786, 3111]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_1786_3111.md) · [`[0, 376, 2786, 1]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_1.md) · [`[0, 376, 2786, 180]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_180.md) · [`[0, 376, 2786, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_345.md) · [`[0, 376, 2786, 636]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_636.md) · [`[0, 376, 2786, 972]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_972.md) · [`[0, 376, 2786, 1220]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_1220.md) · [`[0, 376, 2786, 1344]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_1344.md)

[`[0, 376, 2786, 1661]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_1661.md) · [`[0, 376, 2786, 1911]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_1911.md) · [`[0, 376, 2786, 1915]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_1915.md) · [`[0, 376, 2786, 2036]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2036.md)

</details>

<details>
<summary>Books 101–200 · [0, 376, 2786, 2120] to [0, 401, 536, 1935]</summary>

[`[0, 376, 2786, 2120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2120.md) · [`[0, 376, 2786, 2144]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2144.md) · [`[0, 376, 2786, 2361]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2361.md) · [`[0, 376, 2786, 2420]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2420.md) · [`[0, 376, 2786, 2490]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2490.md) · [`[0, 376, 2786, 2605]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2605.md) · [`[0, 376, 2786, 2611]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2611.md) · [`[0, 376, 2786, 2645]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2786_2645.md)

[`[0, 376, 2911, 378, 1012]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_378_1012.md) · [`[0, 376, 2911, 961]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_961.md) · [`[0, 376, 2911, 970]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_970.md) · [`[0, 376, 2911, 1370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_1370.md) · [`[0, 376, 2911, 1477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_1477.md) · [`[0, 376, 2911, 2167, 964]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_2167_964.md) · [`[0, 376, 2911, 2245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_2245.md) · [`[0, 376, 2911, 2861]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_2861.md)

[`[0, 376, 2911, 3044, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_3044_0.md) · [`[0, 376, 2911, 3044, 0, 989]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_376_2911_3044_0_989.md) · [`[0, 377, 299, 2039]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_299_2039.md) · [`[0, 377, 528, 890]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_528_890.md) · [`[0, 377, 528, 924, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_528_924_0.md) · [`[0, 377, 528, 924, 0, 2270]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_528_924_0_2270.md) · [`[0, 377, 528, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_528_2870.md) · [`[0, 377, 528, 2965]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_528_2965.md)

[`[0, 377, 1041, 1615]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1041_1615.md) · [`[0, 377, 1149, 1014, 1014]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_1014.md) · [`[0, 377, 1149, 1014, 1014, 917, 0, 1014]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n8_571b8e12.md) · [`[0, 377, 1149, 1014, 1014, 1736, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n7_adced095.md) · [`[0, 377, 1149, 1014, 1014, 1736, 0, 914]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n8_567094e5.md) · [`[0, 377, 1149, 1014, 1014, 1895, 1014]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n7_a9b09d90.md) · [`[0, 377, 1149, 1014, 1014, 2063]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_1014_2063.md) · [`[0, 377, 1149, 1014, 1014, 2063, 2664, 377]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n8_8cadc821.md)

[`[0, 377, 1149, 1014, 1014, 2063, 2764]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n7_9bafb3b6.md) · [`[0, 377, 1149, 1014, 1014, 2063, 2764, 2264]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n8_8b9b7bea.md) · [`[0, 377, 1149, 1014, 1014, 2063, 2820, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_1014_n8_8f416aca.md) · [`[0, 377, 1149, 2245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1149_2245.md) · [`[0, 377, 1781, 1486]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1781_1486.md) · [`[0, 377, 1781, 2603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1781_2603.md) · [`[0, 377, 1787, 106]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1787_106.md) · [`[0, 377, 1787, 1362]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1787_1362.md)

[`[0, 377, 1787, 1626, 170, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1787_1626_170_0.md) · [`[0, 377, 1787, 1626, 1263, 1626]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1787_1626_1263_1626.md) · [`[0, 377, 1787, 1626, 1495, 1986]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1787_1626_1495_1986.md) · [`[0, 377, 1787, 2600]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_1787_2600.md) · [`[0, 377, 2137, 741]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_2137_741.md) · [`[0, 377, 2137, 1362]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_2137_1362.md) · [`[0, 377, 2137, 2246]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_2137_2246.md) · [`[0, 377, 2391, 370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_2391_370.md)

[`[0, 377, 3006, 1355]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_3006_1355.md) · [`[0, 377, 3006, 2215]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_377_3006_2215.md) · [`[0, 378, 404, 2877, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_404_2877_0.md) · [`[0, 378, 544, 870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_870.md) · [`[0, 378, 544, 1164, 1164]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1164_1164.md) · [`[0, 378, 544, 1164, 1164, 960, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1164_n7_f777a695.md) · [`[0, 378, 544, 1164, 1164, 2070, 1164]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1164_n7_10e9c077.md) · [`[0, 378, 544, 1164, 1164, 2738]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1164_1164_2738.md)

[`[0, 378, 544, 1164, 1164, 2738, 35]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1164_n7_0cf725ea.md) · [`[0, 378, 544, 1164, 1164, 2845, 378]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1164_n7_0de1d37e.md) · [`[0, 378, 544, 1475]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_544_1475.md) · [`[0, 378, 1013, 1290]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_1013_1290.md) · [`[0, 378, 1013, 1502, 1502]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_1013_1502_1502.md) · [`[0, 378, 1772, 1037, 1037, 1363, 0, 1772]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_1772_1037_n8_1a81c644.md) · [`[0, 378, 1772, 1037, 1037, 2360, 1772]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_1772_1037_n7_515f30e7.md) · [`[0, 378, 1772, 2795]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_1772_2795.md)

[`[0, 378, 2252, 1850]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_2252_1850.md) · [`[0, 378, 2252, 2112]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_2252_2112.md) · [`[0, 378, 2888, 513, 513]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_2888_513_513.md) · [`[0, 378, 2888, 513, 513, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_2888_513_513_0.md) · [`[0, 378, 2888, 513, 513, 2414]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_2888_513_513_2414.md) · [`[0, 378, 3019, 2850]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_378_3019_2850.md) · [`[0, 379, 264, 855]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_264_855.md) · [`[0, 379, 264, 2602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_264_2602.md)

[`[0, 379, 1508, 994]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_1508_994.md) · [`[0, 379, 1508, 1904]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_1508_1904.md) · [`[0, 379, 2171, 1315]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_2171_1315.md) · [`[0, 379, 2423, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_2423_2745.md) · [`[0, 379, 2789, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_2789_2870.md) · [`[0, 379, 3039, 1370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_379_3039_1370.md) · [`[0, 391, 1028, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_391_1028_995.md) · [`[0, 391, 1536, 997]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_391_1536_997.md)

[`[0, 391, 2169, 778]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_391_2169_778.md) · [`[0, 391, 2411, 1494]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_391_2411_1494.md) · [`[0, 393, 1652, 370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_393_1652_370.md) · [`[0, 393, 2788, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_393_2788_244.md) · [`[0, 393, 2879, 600]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_393_2879_600.md) · [`[0, 396, 2154, 730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_396_2154_730.md) · [`[0, 397, 281, 2602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_397_281_2602.md) · [`[0, 397, 893, 2205]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_397_893_2205.md)

[`[0, 398, 406, 2370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_398_406_2370.md) · [`[0, 399, 514, 605]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_399_514_605.md) · [`[0, 399, 1041, 2225]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_399_1041_2225.md) · [`[0, 401, 536, 205]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_205.md) · [`[0, 401, 536, 395]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_395.md) · [`[0, 401, 536, 820]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_820.md) · [`[0, 401, 536, 1715]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_1715.md) · [`[0, 401, 536, 1720]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_1720.md)

[`[0, 401, 536, 1740]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_1740.md) · [`[0, 401, 536, 1850]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_1850.md) · [`[0, 401, 536, 1925]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_1925.md) · [`[0, 401, 536, 1935]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_536_1935.md)

</details>

<details>
<summary>Books 201–300 · [0, 401, 1129, 2185] to [46, 2749]</summary>

[`[0, 401, 1129, 2185]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_1129_2185.md) · [`[0, 401, 2761, 120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_2761_120.md) · [`[0, 401, 2761, 820]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_401_2761_820.md) · [`[0, 402, 298, 765]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_298_765.md) · [`[0, 402, 1626, 1245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_1626_1245.md) · [`[0, 402, 1626, 2690]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_1626_2690.md) · [`[0, 402, 1649, 864]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_1649_864.md) · [`[0, 402, 1762, 25]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_1762_25.md)

[`[0, 402, 1762, 2355]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_1762_2355.md) · [`[0, 402, 2799, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_402_2799_2620.md) · [`[0, 403, 513, 2225]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_403_513_2225.md) · [`[0, 403, 913, 738]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_403_913_738.md) · [`[0, 403, 3038, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_403_3038_2995.md) · [`[0, 428, 2744]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_428_2744.md) · [`[0, 498]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_498.md) · [`[0, 498, 2382]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_498_2382.md)

[`[0, 498, 2495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_498_2495.md) · [`[0, 498, 3042]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_498_3042.md) · [`[0, 499, 77]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_77.md) · [`[0, 499, 514]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_514.md) · [`[0, 499, 870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_870.md) · [`[0, 499, 1527]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_1527.md) · [`[0, 499, 1633]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_1633.md) · [`[0, 499, 2650]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_2650.md)

[`[0, 499, 2923]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_499_2923.md) · [`[0, 527, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_527_2745.md) · [`[0, 528, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_528_1870.md) · [`[0, 585, 2110]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_585_2110.md) · [`[0, 604, 173]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_604_173.md) · [`[0, 623]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_623.md) · [`[0, 623, 520]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_623_520.md) · [`[0, 623, 763]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_623_763.md)

[`[0, 623, 1420]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_623_1420.md) · [`[0, 623, 1545]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_623_1545.md) · [`[0, 623, 1796]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_623_1796.md) · [`[0, 624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_624.md) · [`[0, 624, 170]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_624_170.md) · [`[0, 624, 395]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_624_395.md) · [`[0, 624, 589]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_624_589.md) · [`[0, 853, 177]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_853_177.md)

[`[0, 853, 1735]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_853_1735.md) · [`[0, 853, 2235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_853_2235.md) · [`[0, 853, 2535]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_853_2535.md) · [`[0, 872, 274]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_274.md) · [`[0, 872, 524]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_524.md) · [`[0, 872, 826]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_826.md) · [`[0, 872, 1271]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_1271.md) · [`[0, 872, 1999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_1999.md)

[`[0, 872, 2170]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_2170.md) · [`[0, 872, 2496]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_2496.md) · [`[0, 872, 2913]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_872_2913.md) · [`[0, 873, 395]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_873_395.md) · [`[0, 873, 517]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_873_517.md) · [`[0, 873, 1145]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_873_1145.md) · [`[0, 873, 1542]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_873_1542.md) · [`[0, 873, 1782]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_873_1782.md)

[`[0, 873, 1890]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_873_1890.md) · [`[0, 874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_874.md) · [`[0, 874, 1145]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_874_1145.md) · [`[0, 874, 2295]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_874_2295.md) · [`[0, 874, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_874_2745.md) · [`[0, 874, 3002]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_874_3002.md) · [`[0, 1122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_1122.md) · [`[0, 1498]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_1498.md)

[`[0, 1499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_1499.md) · [`[0, 2120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_2120.md) · [`[0, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_2123.md) · [`[0, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_0_2124.md) · [`[1, 745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1_745.md) · [`[1, 872]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1_872.md) · [`[1, 997]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1_997.md) · [`[2, 1120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2_1120.md)

[`[2, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2_2123.md) · [`[3, 247]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3_247.md) · [`[3, 372]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3_372.md) · [`[3, 738]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3_738.md) · [`[3, 1745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3_1745.md) · [`[3, 2242]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3_2242.md) · [`[4, 1120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_4_1120.md) · [`[5, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_245.md)

[`[5, 247]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_247.md) · [`[5, 372]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_372.md) · [`[5, 496]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_496.md) · [`[5, 497]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_497.md) · [`[5, 2120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_2120.md) · [`[5, 2860]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_5_2860.md) · [`[10]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_10.md) · [`[10, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_10_0.md)

[`[19, 1475]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_19_1475.md) · [`[25, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_25_126.md) · [`[25, 249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_25_249.md) · [`[40, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_40_229.md) · [`[40, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_40_853.md) · [`[40, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_40_2101.md) · [`[41, 975]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_41_975.md) · [`[42, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_42_2124.md)

[`[42, 2749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_42_2749.md) · [`[44, 2747]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_44_2747.md) · [`[46, 1499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_46_1499.md) · [`[46, 2749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_46_2749.md)

</details>

<details>
<summary>Books 301–400 · [48, 2124] to [235, 75]</summary>

[`[48, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_48_2124.md) · [`[52, 120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_52_120.md) · [`[59, 2727]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_59_2727.md) · [`[59, 2852]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_59_2852.md) · [`[68, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_68_351.md) · [`[71, 350]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_71_350.md) · [`[75, 2610]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_75_2610.md) · [`[99, 3122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_99_3122.md)

[`[100, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_100_126.md) · [`[100, 127]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_100_127.md) · [`[100, 128]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_100_128.md) · [`[100, 2821]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_100_2821.md) · [`[101, 3122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_101_3122.md) · [`[104, 125]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_104_125.md) · [`[107, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_107_1995.md) · [`[110, 110]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_110_110.md)

[`[110, 124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_110_124.md) · [`[111, 2495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_111_2495.md) · [`[113, 738]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_113_738.md) · [`[113, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_113_1995.md) · [`[114]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114.md) · [`[114, 14]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_14.md) · [`[114, 49]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_49.md) · [`[114, 164]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_164.md)

[`[114, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_229.md) · [`[114, 279]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_279.md) · [`[114, 394]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_394.md) · [`[114, 509]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_509.md) · [`[114, 624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_624.md) · [`[114, 739]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_739.md) · [`[114, 854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_854.md) · [`[114, 969]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_969.md)

[`[114, 1084]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_1084.md) · [`[114, 1199]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_1199.md) · [`[114, 1314]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_1314.md) · [`[114, 1429]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_1429.md) · [`[114, 1794]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_1794.md) · [`[114, 1909]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_1909.md) · [`[114, 2024]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2024.md) · [`[114, 2139]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2139.md)

[`[114, 2254]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2254.md) · [`[114, 2369]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2369.md) · [`[114, 2484]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2484.md) · [`[114, 2599]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2599.md) · [`[114, 2714]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2714.md) · [`[114, 2829]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2829.md) · [`[114, 2944]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_2944.md) · [`[114, 3059]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_114_3059.md)

[`[118, 1370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_118_1370.md) · [`[118, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_118_2374.md) · [`[118, 3122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_118_3122.md) · [`[121, 1624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_121_1624.md) · [`[121, 2495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_121_2495.md) · [`[122, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_122_2124.md) · [`[122, 2249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_122_2249.md) · [`[124, 125]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_124_125.md)

[`[124, 997]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_124_997.md) · [`[125, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_125_126.md) · [`[125, 624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_125_624.md) · [`[125, 872]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_125_872.md) · [`[125, 2120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_125_2120.md) · [`[127, 1362]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_127_1362.md) · [`[128, 1620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_128_1620.md) · [`[129, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_129_995.md)

[`[130, 246]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_130_246.md) · [`[130, 371]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_130_371.md) · [`[130, 870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_130_870.md) · [`[130, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_130_995.md) · [`[133, 1492]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_133_1492.md) · [`[150, 2495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_150_2495.md) · [`[153, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_153_1870.md) · [`[155, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_155_1870.md)

[`[167, 2249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_167_2249.md) · [`[167, 2499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_167_2499.md) · [`[167, 2749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_167_2749.md) · [`[171, 1624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_171_1624.md) · [`[171, 2749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_171_2749.md) · [`[173, 120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_173_120.md) · [`[200, 745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_200_745.md) · [`[225, 273]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_225_273.md)

[`[225, 276]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_225_276.md) · [`[225, 301]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_225_301.md) · [`[225, 897]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_225_897.md) · [`[225, 946]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_225_946.md) · [`[225, 2176]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_225_2176.md) · [`[226, 2895]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_226_2895.md) · [`[226, 3122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_226_3122.md) · [`[227, 320]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_227_320.md)

[`[230, 154]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_230_154.md) · [`[230, 298]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_230_298.md) · [`[231, 1522]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_231_1522.md) · [`[231, 1754]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_231_1754.md) · [`[235, 0]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_0.md) · [`[235, 25]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_25.md) · [`[235, 28]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_28.md) · [`[235, 36]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_36.md)

[`[235, 50]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_50.md) · [`[235, 52]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_52.md) · [`[235, 61]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_61.md) · [`[235, 75]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_75.md)

</details>

<details>
<summary>Books 401–500 · [235, 86] to [261, 865]</summary>

[`[235, 86]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_86.md) · [`[235, 100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_100.md) · [`[235, 102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_102.md) · [`[235, 175]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_175.md) · [`[235, 177]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_177.md) · [`[235, 180]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_180.md) · [`[235, 225]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_225.md) · [`[235, 235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_235.md)

[`[235, 300]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_300.md) · [`[235, 303]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_303.md) · [`[235, 328]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_328.md) · [`[235, 336]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_336.md) · [`[235, 350]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_350.md) · [`[235, 355]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_355.md) · [`[235, 475]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_475.md) · [`[235, 729]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_729.md)

[`[235, 872]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_872.md) · [`[235, 980]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_980.md) · [`[235, 1105]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_1105.md) · [`[235, 2603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_2603.md) · [`[235, 2874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_2874.md) · [`[235, 2999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_2999.md) · [`[235, 3124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_235_3124.md) · [`[236, 45]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_236_45.md)

[`[237, 1]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_237_1.md) · [`[237, 35]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_237_35.md) · [`[237, 124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_237_124.md) · [`[237, 999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_237_999.md) · [`[237, 2610]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_237_2610.md) · [`[238, 125]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_125.md) · [`[238, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_126.md) · [`[238, 178]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_178.md)

[`[238, 325]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_325.md) · [`[238, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_345.md) · [`[238, 374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_374.md) · [`[238, 2016]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_2016.md) · [`[238, 2871]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_238_2871.md) · [`[239, 441]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_239_441.md) · [`[239, 1021]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_239_1021.md) · [`[239, 2898]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_239_2898.md)

[`[241, 1986]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_241_1986.md) · [`[242, 2131]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_242_2131.md) · [`[242, 2631]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_242_2631.md) · [`[243, 2005]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_243_2005.md) · [`[244, 2381]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_244_2381.md) · [`[244, 2383]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_244_2383.md) · [`[244, 2626]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_244_2626.md) · [`[244, 2633]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_244_2633.md)

[`[244, 2878]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_244_2878.md) · [`[245, 175]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_245_175.md) · [`[245, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_245_245.md) · [`[245, 252]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_245_252.md) · [`[245, 2115]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_245_2115.md) · [`[246, 130]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_130.md) · [`[246, 755]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_755.md) · [`[246, 1002]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_1002.md)

[`[246, 1130]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_1130.md) · [`[246, 1377]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_1377.md) · [`[246, 1627]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_1627.md) · [`[246, 2375]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_246_2375.md) · [`[247, 255]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_247_255.md) · [`[247, 505]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_247_505.md) · [`[247, 751]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_247_751.md) · [`[247, 1755]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_247_1755.md)

[`[247, 2003]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_247_2003.md) · [`[247, 2251]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_247_2251.md) · [`[249, 275]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_249_275.md) · [`[251, 870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_251_870.md) · [`[255, 622]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_255_622.md) · [`[255, 1495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_255_1495.md) · [`[258, 613]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_258_613.md) · [`[259, 866]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_259_866.md)

[`[260, 1]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_1.md) · [`[260, 26]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_26.md) · [`[260, 35]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_35.md) · [`[260, 85]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_85.md) · [`[260, 110]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_110.md) · [`[260, 135]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_135.md) · [`[260, 241]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_241.md) · [`[260, 243]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_243.md)

[`[260, 370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_370.md) · [`[260, 485]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_485.md) · [`[260, 620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_620.md) · [`[260, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_853.md) · [`[260, 866]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_866.md) · [`[260, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_868.md) · [`[260, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_995.md) · [`[260, 1110]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_1110.md)

[`[260, 1235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_1235.md) · [`[260, 1735]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_1735.md) · [`[260, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_1995.md) · [`[260, 2104]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2104.md) · [`[260, 2116]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2116.md) · [`[260, 2118]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2118.md) · [`[260, 2229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2229.md) · [`[260, 2485]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2485.md)

[`[260, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2745.md) · [`[260, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_260_2995.md) · [`[261, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_603.md) · [`[261, 865]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_865.md)

</details>

<details>
<summary>Books 501–600 · [261, 1111] to [295, 2123]</summary>

[`[261, 1111]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_1111.md) · [`[261, 1494]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_1494.md) · [`[261, 1605]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_1605.md) · [`[261, 1736]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_1736.md) · [`[261, 1861]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_1861.md) · [`[261, 2728]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_261_2728.md) · [`[262, 605]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_262_605.md) · [`[262, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_262_868.md)

[`[262, 1730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_262_1730.md) · [`[262, 2100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_262_2100.md) · [`[262, 2749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_262_2749.md) · [`[263, 242]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_263_242.md) · [`[264, 2747]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_264_2747.md) · [`[270, 26]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_26.md) · [`[270, 76]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_76.md) · [`[270, 101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_101.md)

[`[270, 102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_102.md) · [`[270, 103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_103.md) · [`[270, 228]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_228.md) · [`[270, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_229.md) · [`[270, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_245.md) · [`[270, 247]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_247.md) · [`[270, 326]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_326.md) · [`[270, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_351.md)

[`[270, 352]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_352.md) · [`[270, 353]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_353.md) · [`[270, 366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_366.md) · [`[270, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_476.md) · [`[270, 478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_478.md) · [`[270, 495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_495.md) · [`[270, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_601.md) · [`[270, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_602.md)

[`[270, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_603.md) · [`[270, 620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_620.md) · [`[270, 622]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_622.md) · [`[270, 624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_624.md) · [`[270, 852]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_852.md) · [`[270, 854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_854.md) · [`[270, 874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_874.md) · [`[270, 977]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_977.md)

[`[270, 1102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1102.md) · [`[270, 1104]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1104.md) · [`[270, 1121]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1121.md) · [`[270, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1227.md) · [`[270, 1246]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1246.md) · [`[270, 1249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1249.md) · [`[270, 1601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1601.md) · [`[270, 1726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1726.md)

[`[270, 1729]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1729.md) · [`[270, 1853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1853.md) · [`[270, 1854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1854.md) · [`[270, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1870.md) · [`[270, 1874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_1874.md) · [`[270, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2123.md) · [`[270, 2354]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2354.md) · [`[270, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2374.md)

[`[270, 2476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2476.md) · [`[270, 2498]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2498.md) · [`[270, 2499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2499.md) · [`[270, 2735]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_270_2735.md) · [`[275, 2102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_275_2102.md) · [`[285, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_126.md) · [`[285, 366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_366.md) · [`[285, 370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_370.md)

[`[285, 610]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_610.md) · [`[285, 616]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_616.md) · [`[285, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_853.md) · [`[285, 854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_854.md) · [`[285, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_868.md) · [`[285, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_995.md) · [`[285, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_2101.md) · [`[285, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_2745.md)

[`[285, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_285_2995.md) · [`[286, 1240]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_286_1240.md) · [`[286, 1477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_286_1477.md) · [`[286, 1479]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_286_1479.md) · [`[286, 1611]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_286_1611.md) · [`[287, 230]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_287_230.md) · [`[287, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_287_853.md) · [`[287, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_287_2101.md)

[`[287, 2729]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_287_2729.md) · [`[288, 3124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_288_3124.md) · [`[289, 855]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_289_855.md) · [`[289, 2100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_289_2100.md) · [`[294, 114]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_294_114.md) · [`[294, 120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_294_120.md) · [`[295, 372]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_372.md) · [`[295, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_476.md)

[`[295, 495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_495.md) · [`[295, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_601.md) · [`[295, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_602.md) · [`[295, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_603.md) · [`[295, 999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_999.md) · [`[295, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_1227.md) · [`[295, 1246]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_1246.md) · [`[295, 1249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_1249.md)

[`[295, 1603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_1603.md) · [`[295, 1851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_1851.md) · [`[295, 1853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_1853.md) · [`[295, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2123.md)

</details>

<details>
<summary>Books 601–700 · [295, 2124] to [420, 352]</summary>

[`[295, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2124.md) · [`[295, 2248]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2248.md) · [`[295, 2249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2249.md) · [`[295, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2374.md) · [`[295, 2498]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2498.md) · [`[295, 2735]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_295_2735.md) · [`[310, 249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_310_249.md) · [`[310, 335]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_310_335.md)

[`[310, 360]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_310_360.md) · [`[310, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_310_853.md) · [`[310, 2103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_310_2103.md) · [`[310, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_310_2870.md) · [`[311, 1479]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_311_1479.md) · [`[311, 2230]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_311_2230.md) · [`[312, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_312_603.md) · [`[312, 3101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_312_3101.md)

[`[313, 2477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_313_2477.md) · [`[314, 1478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_314_1478.md) · [`[320, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_320_351.md) · [`[335, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_335_2745.md) · [`[336, 1861]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_336_1861.md) · [`[342, 1362]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_342_1362.md) · [`[345, 26]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_345_26.md) · [`[345, 102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_345_102.md)

[`[345, 103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_345_103.md) · [`[350, 148]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_350_148.md) · [`[350, 422]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_350_422.md) · [`[350, 1046]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_350_1046.md) · [`[351, 147]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_351_147.md) · [`[351, 420]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_351_420.md) · [`[351, 2920]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_351_2920.md) · [`[352, 2645]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_352_2645.md)

[`[354, 1370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_354_1370.md) · [`[358, 379]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_358_379.md) · [`[360, 85]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_360_85.md) · [`[360, 124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_360_124.md) · [`[360, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_360_345.md) · [`[360, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_360_1995.md) · [`[360, 2985]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_360_2985.md) · [`[362, 231]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_362_231.md)

[`[362, 262]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_362_262.md) · [`[362, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_362_853.md) · [`[362, 2100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_362_2100.md) · [`[362, 2106]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_362_2106.md) · [`[363, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_363_345.md) · [`[363, 2726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_363_2726.md) · [`[364, 230]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_364_230.md) · [`[364, 250]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_364_250.md)

[`[364, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_364_345.md) · [`[364, 850]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_364_850.md) · [`[364, 1296]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_364_1296.md) · [`[364, 2757]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_364_2757.md) · [`[367, 756]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_367_756.md) · [`[369, 753]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_369_753.md) · [`[369, 2258]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_369_2258.md) · [`[370, 129]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_370_129.md)

[`[370, 146]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_370_146.md) · [`[370, 148]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_370_148.md) · [`[370, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_370_2620.md) · [`[370, 2874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_370_2874.md) · [`[371, 130]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_371_130.md) · [`[371, 502]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_371_502.md) · [`[371, 750]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_371_750.md) · [`[371, 1122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_371_1122.md)

[`[372, 1628]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_372_1628.md) · [`[380, 1745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_380_1745.md) · [`[383, 369]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_383_369.md) · [`[385, 241]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_385_241.md) · [`[385, 249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_385_249.md) · [`[385, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_385_995.md) · [`[385, 1235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_385_1235.md) · [`[385, 1245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_385_1245.md)

[`[385, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_385_2870.md) · [`[388, 2105]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_388_2105.md) · [`[388, 3101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_388_3101.md) · [`[395, 228]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_228.md) · [`[395, 372]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_372.md) · [`[395, 497]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_497.md) · [`[395, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_601.md) · [`[395, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_602.md)

[`[395, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_603.md) · [`[395, 851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_851.md) · [`[395, 999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_999.md) · [`[395, 1103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_1103.md) · [`[395, 1124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_1124.md) · [`[395, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_1227.md) · [`[395, 1476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_1476.md) · [`[395, 1727]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_1727.md)

[`[395, 1749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_1749.md) · [`[395, 2248]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_2248.md) · [`[395, 2373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_395_2373.md) · [`[410, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_410_868.md) · [`[410, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_410_995.md) · [`[410, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_410_2870.md) · [`[410, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_410_2995.md) · [`[413, 2999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_413_2999.md)

[`[414, 2997]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_414_2997.md) · [`[420, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_245.md) · [`[420, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_351.md) · [`[420, 352]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_352.md)

</details>

<details>
<summary>Books 701–800 · [420, 476] to [521, 1986]</summary>

[`[420, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_476.md) · [`[420, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_477.md) · [`[420, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_601.md) · [`[420, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_602.md) · [`[420, 1101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_1101.md) · [`[420, 1603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_1603.md) · [`[420, 1726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_1726.md) · [`[420, 1728]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_1728.md)

[`[420, 1749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_1749.md) · [`[420, 2248]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_2248.md) · [`[420, 2249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_2249.md) · [`[420, 2373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_2373.md) · [`[420, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_420_2374.md) · [`[455, 2610]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_455_2610.md) · [`[475, 1801]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_475_1801.md) · [`[485, 2860]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_485_2860.md)

[`[485, 2985]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_485_2985.md) · [`[486, 490]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_486_490.md) · [`[486, 1624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_486_1624.md) · [`[487, 41]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_41.md) · [`[487, 419]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_419.md) · [`[487, 424]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_424.md) · [`[487, 441]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_441.md) · [`[487, 666]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_666.md)

[`[487, 987]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_987.md) · [`[487, 1229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_1229.md) · [`[487, 2100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_2100.md) · [`[487, 2874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_487_2874.md) · [`[488, 329]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_488_329.md) · [`[488, 365]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_488_365.md) · [`[488, 454]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_488_454.md) · [`[488, 470]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_488_470.md)

[`[489, 270]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_270.md) · [`[489, 308]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_308.md) · [`[489, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_345.md) · [`[489, 375]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_375.md) · [`[489, 391]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_391.md) · [`[489, 468]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_468.md) · [`[489, 520]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_520.md) · [`[489, 671]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_671.md)

[`[489, 690]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_690.md) · [`[489, 1127]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_1127.md) · [`[489, 1501]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_1501.md) · [`[489, 1622]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_1622.md) · [`[489, 2373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_489_2373.md) · [`[492, 1756]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_492_1756.md) · [`[492, 2006]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_492_2006.md) · [`[493, 2130]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_493_2130.md)

[`[494, 1756]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_494_1756.md) · [`[495, 304]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_304.md) · [`[495, 385]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_385.md) · [`[495, 402]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_402.md) · [`[495, 452]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_452.md) · [`[495, 504]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_504.md) · [`[495, 529]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_529.md) · [`[495, 577]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_577.md)

[`[495, 579]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_579.md) · [`[495, 879]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_879.md) · [`[495, 1010]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_1010.md) · [`[495, 1634]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_1634.md) · [`[495, 1635]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_495_1635.md) · [`[497, 374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_497_374.md) · [`[497, 3001]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_497_3001.md) · [`[505, 1118]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_505_1118.md)

[`[505, 2729]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_505_2729.md) · [`[507, 1245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_507_1245.md) · [`[509, 1243]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_509_1243.md) · [`[510, 860]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_860.md) · [`[510, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_868.md) · [`[510, 1853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_1853.md) · [`[510, 2116]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_2116.md) · [`[510, 2118]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_2118.md)

[`[510, 2235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_2235.md) · [`[510, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_2745.md) · [`[510, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_2870.md) · [`[510, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_510_2995.md) · [`[511, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_511_244.md) · [`[511, 1486]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_511_1486.md) · [`[511, 1494]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_511_1494.md) · [`[511, 3103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_511_3103.md)

[`[512, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_512_868.md) · [`[512, 2749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_512_2749.md) · [`[520, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_226.md) · [`[520, 228]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_228.md) · [`[520, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_229.md) · [`[520, 247]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_247.md) · [`[520, 352]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_352.md) · [`[520, 353]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_353.md)

[`[520, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_477.md) · [`[520, 497]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_497.md) · [`[520, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_602.md) · [`[520, 854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_854.md) · [`[520, 874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_874.md) · [`[520, 977]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_977.md) · [`[520, 1102]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_1102.md) · [`[520, 1477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_1477.md)

[`[520, 1601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_1601.md) · [`[520, 2373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_2373.md) · [`[520, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_520_2374.md) · [`[521, 1986]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_521_1986.md)

</details>

<details>
<summary>Books 801–900 · [535, 235] to [987, 2062]</summary>

[`[535, 235]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_235.md) · [`[535, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_853.md) · [`[535, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_2101.md) · [`[535, 2118]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_2118.md) · [`[535, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_2745.md) · [`[535, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_2870.md) · [`[535, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_535_2995.md) · [`[536, 228]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_536_228.md)

[`[536, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_536_229.md) · [`[536, 1479]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_536_1479.md) · [`[536, 2730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_536_2730.md) · [`[537, 230]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_537_230.md) · [`[537, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_537_853.md) · [`[538, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_538_226.md) · [`[538, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_538_229.md) · [`[539, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_539_853.md)

[`[545, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_226.md) · [`[545, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_476.md) · [`[545, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_477.md) · [`[545, 497]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_497.md) · [`[545, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_601.md) · [`[545, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_602.md) · [`[545, 999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_999.md) · [`[545, 1124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_1124.md)

[`[545, 1624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_1624.md) · [`[545, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_2123.md) · [`[545, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_2124.md) · [`[545, 2248]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_2248.md) · [`[545, 2373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_2373.md) · [`[545, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_545_2374.md) · [`[560, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_560_853.md) · [`[564, 850]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_564_850.md)

[`[564, 1100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_564_1100.md) · [`[602, 2270]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_602_2270.md) · [`[610, 2860]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_610_2860.md) · [`[611, 745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_611_745.md) · [`[611, 992]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_611_992.md) · [`[612, 76]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_612_76.md) · [`[612, 91]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_612_91.md) · [`[612, 241]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_612_241.md)

[`[612, 366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_612_366.md) · [`[612, 2689]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_612_2689.md) · [`[613, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_613_1995.md) · [`[613, 2738]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_613_2738.md) · [`[613, 2869]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_613_2869.md) · [`[614, 258]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_614_258.md) · [`[614, 1002]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_614_1002.md) · [`[614, 1440]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_614_1440.md)

[`[614, 2246]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_614_2246.md) · [`[614, 2875]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_614_2875.md) · [`[617, 1506]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_617_1506.md) · [`[619, 1131]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_619_1131.md) · [`[619, 2371]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_619_2371.md) · [`[620, 149]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_149.md) · [`[620, 151]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_151.md) · [`[620, 174]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_174.md)

[`[620, 196]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_196.md) · [`[620, 279]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_279.md) · [`[620, 751]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_751.md) · [`[620, 759]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_759.md) · [`[620, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_620_2123.md) · [`[622, 1505]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_622_1505.md) · [`[624, 125]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_624_125.md) · [`[737, 1237]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_737_1237.md)

[`[754, 1118]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_754_1118.md) · [`[754, 2366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_754_2366.md) · [`[755, 246]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_755_246.md) · [`[851, 3017]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_851_3017.md) · [`[852, 516]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_852_516.md) · [`[853, 894]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_853_894.md) · [`[854, 321]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_854_321.md) · [`[860, 2748]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_860_2748.md)

[`[860, 2998]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_860_2998.md) · [`[861, 2247]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_861_2247.md) · [`[863, 2257]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_863_2257.md) · [`[866, 1127]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_866_1127.md) · [`[866, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_866_1995.md) · [`[867, 2499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_867_2499.md) · [`[870, 279]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_870_279.md) · [`[872, 2001]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_872_2001.md)

[`[877, 2493]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_877_2493.md) · [`[879, 993]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_879_993.md) · [`[880, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_880_1870.md) · [`[887, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_887_2101.md) · [`[887, 2730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_887_2730.md) · [`[888, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_888_244.md) · [`[895, 352]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_895_352.md) · [`[895, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_895_601.md)

[`[895, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_895_603.md) · [`[895, 1101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_895_1101.md) · [`[895, 1226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_895_1226.md) · [`[895, 1728]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_895_1728.md) · [`[920, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_920_476.md) · [`[920, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_920_601.md) · [`[920, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_920_602.md) · [`[920, 1478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_920_1478.md)

[`[920, 1853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_920_1853.md) · [`[987, 867]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_987_867.md) · [`[987, 2037]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_987_2037.md) · [`[987, 2062]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_987_2062.md)

</details>

<details>
<summary>Books 901–1000 · [991, 2367] to [1638, 1851]</summary>

[`[991, 2367]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_991_2367.md) · [`[993, 1874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_993_1874.md) · [`[995, 129]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_995_129.md) · [`[995, 177]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_995_177.md) · [`[1014, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1014_2101.md) · [`[1014, 2730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1014_2730.md) · [`[1020, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1020_601.md) · [`[1020, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1020_602.md)

[`[1020, 1226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1020_1226.md) · [`[1020, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1020_1227.md) · [`[1045, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1045_476.md) · [`[1045, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1045_601.md) · [`[1045, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1045_602.md) · [`[1045, 1726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1045_1726.md) · [`[1105, 396]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1105_396.md) · [`[1112, 330]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1112_330.md)

[`[1112, 580]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1112_580.md) · [`[1112, 1370]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1112_1370.md) · [`[1113, 256]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1113_256.md) · [`[1113, 1131]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1113_1131.md) · [`[1113, 2872]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1113_2872.md) · [`[1113, 2997]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1113_2997.md) · [`[1113, 3122]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1113_3122.md) · [`[1115, 1626]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1115_1626.md)

[`[1118, 505]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1118_505.md) · [`[1118, 754]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1118_754.md) · [`[1118, 1874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1118_1874.md) · [`[1118, 2004]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1118_2004.md) · [`[1120, 120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1120_120.md) · [`[1120, 451]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1120_451.md) · [`[1120, 576]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1120_576.md) · [`[1120, 1503]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1120_1503.md)

[`[1120, 1753]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1120_1753.md) · [`[1120, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1120_2620.md) · [`[1126, 1120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1126_1120.md) · [`[1130, 1495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1130_1495.md) · [`[1131, 619]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1131_619.md) · [`[1145, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_351.md) · [`[1145, 478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_478.md) · [`[1145, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_601.md)

[`[1145, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_603.md) · [`[1145, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_853.md) · [`[1145, 854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_854.md) · [`[1145, 976]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_976.md) · [`[1145, 1726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_1726.md) · [`[1145, 1851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_1851.md) · [`[1145, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1145_2101.md) · [`[1160, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1160_853.md)

[`[1160, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1160_2101.md) · [`[1161, 1477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1161_1477.md) · [`[1161, 2725]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1161_2725.md) · [`[1162, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1162_853.md) · [`[1163, 1477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1163_1477.md) · [`[1164, 2100]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1164_2100.md) · [`[1170, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1170_476.md) · [`[1170, 1478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1170_1478.md)

[`[1229, 2671]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1229_2671.md) · [`[1237, 810]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1237_810.md) · [`[1237, 2060]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1237_2060.md) · [`[1237, 2685]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1237_2685.md) · [`[1238, 375]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1238_375.md) · [`[1238, 2881]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1238_2881.md) · [`[1241, 2002]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1241_2002.md) · [`[1243, 3124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1243_3124.md)

[`[1245, 2128]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1245_2128.md) · [`[1253, 372]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1253_372.md) · [`[1255, 868]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1255_868.md) · [`[1258, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1258_244.md) · [`[1440, 1229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1440_1229.md) · [`[1485, 738]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1485_738.md) · [`[1485, 1874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1485_1874.md) · [`[1485, 2624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1485_2624.md)

[`[1486, 176]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1486_176.md) · [`[1486, 252]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1486_252.md) · [`[1487, 1773]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1487_1773.md) · [`[1488, 2623]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1488_2623.md) · [`[1489, 303]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1489_303.md) · [`[1495, 176]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1495_176.md) · [`[1495, 1624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1495_1624.md) · [`[1495, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1495_2124.md)

[`[1495, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1495_2620.md) · [`[1506, 617]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1506_617.md) · [`[1509, 2366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1509_2366.md) · [`[1512, 2978]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1512_2978.md) · [`[1520, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1520_351.md) · [`[1520, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1520_602.md) · [`[1545, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1545_601.md) · [`[1545, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1545_602.md)

[`[1612, 1200]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1612_1200.md) · [`[1620, 127]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1620_127.md) · [`[1620, 128]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1620_128.md) · [`[1620, 345]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1620_345.md) · [`[1620, 1376]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1620_1376.md) · [`[1622, 2368]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1622_2368.md) · [`[1625, 2120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1625_2120.md) · [`[1630, 1491]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1630_1491.md)

[`[1635, 1245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1635_1245.md) · [`[1636, 1855]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1636_1855.md) · [`[1637, 2730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1637_2730.md) · [`[1638, 1851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1638_1851.md)

</details>

<details>
<summary>Books 1001–1100 · [1645, 851] to [2395, 1601]</summary>

[`[1645, 851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1645_851.md) · [`[1670, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1670_601.md) · [`[1670, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1670_602.md) · [`[1670, 1603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1670_1603.md) · [`[1687, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1687_603.md) · [`[1693, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1693_601.md) · [`[1725, 120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1725_120.md) · [`[1739, 1995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1739_1995.md)

[`[1739, 2247]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1739_2247.md) · [`[1744, 1126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1744_1126.md) · [`[1745, 397]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1745_397.md) · [`[1745, 510]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1745_510.md) · [`[1745, 535]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1745_535.md) · [`[1745, 1135]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1745_1135.md) · [`[1745, 2385]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1745_2385.md) · [`[1745, 3010]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1745_3010.md)

[`[1750, 1870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1750_1870.md) · [`[1751, 619]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1751_619.md) · [`[1751, 1745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1751_1745.md) · [`[1755, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1755_245.md) · [`[1757, 1120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1757_1120.md) · [`[1761, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1761_244.md) · [`[1770, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1770_351.md) · [`[1770, 353]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1770_353.md)

[`[1770, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1770_1227.md) · [`[1770, 1601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1770_1601.md) · [`[1770, 1726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1770_1726.md) · [`[1786, 229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1786_229.md) · [`[1787, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1787_2101.md) · [`[1795, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1795_477.md) · [`[1795, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1795_601.md) · [`[1795, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1795_602.md)

[`[1795, 1728]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1795_1728.md) · [`[1860, 2747]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1860_2747.md) · [`[1861, 2736]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1861_2736.md) · [`[1870, 177]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_177.md) · [`[1870, 260]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_260.md) · [`[1870, 285]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_285.md) · [`[1870, 385]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_385.md) · [`[1870, 885]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_885.md)

[`[1870, 1010]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_1010.md) · [`[1870, 1510]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_1510.md) · [`[1870, 2135]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_2135.md) · [`[1870, 2260]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_2260.md) · [`[1870, 2385]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_2385.md) · [`[1870, 2854]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1870_2854.md) · [`[1874, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1874_2870.md) · [`[1877, 495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1877_495.md)

[`[1999, 620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_1999_620.md) · [`[2001, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2001_245.md) · [`[2005, 2491]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2005_2491.md) · [`[2040, 2479]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2040_2479.md) · [`[2102, 275]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2102_275.md) · [`[2112, 2015]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2112_2015.md) · [`[2113]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2113.md) · [`[2120, 280]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2120_280.md)

[`[2120, 998]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2120_998.md) · [`[2124, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2124_2745.md) · [`[2128, 1745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2128_1745.md) · [`[2135, 620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2135_620.md) · [`[2136, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2136_244.md) · [`[2137, 2106]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2137_2106.md) · [`[2138, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2138_244.md) · [`[2138, 1229]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2138_1229.md)

[`[2139, 1728]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2139_1728.md) · [`[2145, 1726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2145_1726.md) · [`[2164, 851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2164_851.md) · [`[2170, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2170_601.md) · [`[2170, 1603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2170_1603.md) · [`[2188, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2188_226.md) · [`[2239, 764]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2239_764.md) · [`[2239, 1978]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2239_1978.md)

[`[2241, 879]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2241_879.md) · [`[2245, 127]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2245_127.md) · [`[2245, 873]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2245_873.md) · [`[2255, 2366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2255_2366.md) · [`[2262, 2730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2262_2730.md) · [`[2264, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2264_853.md) · [`[2270, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2270_601.md) · [`[2295, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2295_476.md)

[`[2295, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2295_477.md) · [`[2295, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2295_601.md) · [`[2351, 890]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2351_890.md) · [`[2362, 1670]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2362_1670.md) · [`[2366, 754]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2366_754.md) · [`[2366, 1500]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2366_1500.md) · [`[2366, 2255]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2366_2255.md) · [`[2370, 426]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2370_426.md)

[`[2370, 523]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2370_523.md) · [`[2370, 573]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2370_573.md) · [`[2370, 3103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2370_3103.md) · [`[2385, 1245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2385_1245.md) · [`[2388, 244]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2388_244.md) · [`[2388, 977]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2388_977.md) · [`[2388, 979]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2388_979.md) · [`[2395, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2395_477.md)

[`[2395, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2395_602.md) · [`[2395, 726]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2395_726.md) · [`[2395, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2395_1227.md) · [`[2395, 1601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2395_1601.md)

</details>

<details>
<summary>Books 1101–1200 · [2410, 2103] to [2995, 2620]</summary>

[`[2410, 2103]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2410_2103.md) · [`[2411, 228]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2411_228.md) · [`[2414, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2414_2101.md) · [`[2420, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2420_476.md) · [`[2420, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2420_477.md) · [`[2479, 756]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2479_756.md) · [`[2479, 1398]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2479_1398.md) · [`[2486, 1515]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2486_1515.md)

[`[2491, 2005]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2491_2005.md) · [`[2493, 1505]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2493_1505.md) · [`[2493, 2755]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2493_2755.md) · [`[2495, 151]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2495_151.md) · [`[2495, 174]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2495_174.md) · [`[2495, 2123]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2495_2123.md) · [`[2495, 2610]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2495_2610.md) · [`[2495, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2495_2620.md)

[`[2499, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2499_245.md) · [`[2504, 870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2504_870.md) · [`[2519, 1605]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2519_1605.md) · [`[2568, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2568_351.md) · [`[2614, 2872]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2614_2872.md) · [`[2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2620.md) · [`[2620, 2120]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2620_2120.md) · [`[2620, 2245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2620_2245.md)

[`[2624, 245]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2624_245.md) · [`[2632, 366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2632_366.md) · [`[2633, 1613]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2633_1613.md) · [`[2739]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739.md) · [`[2739, 129]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_129.md) · [`[2739, 179]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_179.md) · [`[2739, 258]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_258.md) · [`[2739, 473]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_473.md)

[`[2739, 513]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_513.md) · [`[2739, 688]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_688.md) · [`[2739, 783]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_783.md) · [`[2739, 998]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_998.md) · [`[2739, 1093]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_1093.md) · [`[2739, 1403]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_1403.md) · [`[2739, 1833]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_1833.md) · [`[2739, 1928]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_1928.md)

[`[2739, 2238]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_2238.md) · [`[2739, 2453]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_2453.md) · [`[2739, 2548]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_2548.md) · [`[2739, 2978]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_2978.md) · [`[2739, 3073]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2739_3073.md) · [`[2745, 178]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2745_178.md) · [`[2745, 1372]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2745_1372.md) · [`[2755, 2493]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2755_2493.md)

[`[2759, 1118]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2759_1118.md) · [`[2770, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2770_601.md) · [`[2770, 1851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2770_1851.md) · [`[2789, 851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2789_851.md) · [`[2795, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2795_476.md) · [`[2795, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2795_601.md) · [`[2795, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2795_602.md) · [`[2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870.md)

[`[2870, 26]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_26.md) · [`[2870, 76]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_76.md) · [`[2870, 124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_124.md) · [`[2870, 126]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_126.md) · [`[2870, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_226.md) · [`[2870, 249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_249.md) · [`[2870, 495]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_495.md) · [`[2870, 748]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_748.md)

[`[2870, 2121]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_2121.md) · [`[2870, 2735]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_2735.md) · [`[2870, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_2745.md) · [`[2870, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_2870.md) · [`[2870, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2870_2995.md) · [`[2885, 995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2885_995.md) · [`[2888, 2730]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2888_2730.md) · [`[2895, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2895_602.md)

[`[2895, 1227]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2895_1227.md) · [`[2920, 101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2920_101.md) · [`[2920, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2920_351.md) · [`[2920, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2920_476.md) · [`[2920, 602]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2920_602.md) · [`[2987, 368]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2987_368.md) · [`[2987, 428]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2987_428.md) · [`[2987, 437]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2987_437.md)

[`[2987, 1678]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2987_1678.md) · [`[2987, 2303]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2987_2303.md) · [`[2988, 1002]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2988_1002.md) · [`[2989, 745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2989_745.md) · [`[2995, 26]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_26.md) · [`[2995, 151]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_151.md) · [`[2995, 276]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_276.md) · [`[2995, 374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_374.md)

[`[2995, 376]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_376.md) · [`[2995, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_476.md) · [`[2995, 501]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_501.md) · [`[2995, 551]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_551.md) · [`[2995, 601]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_601.md) · [`[2995, 603]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_603.md) · [`[2995, 1747]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_1747.md) · [`[2995, 1999]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_1999.md)

[`[2995, 2249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2249.md) · [`[2995, 2373]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2373.md) · [`[2995, 2499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2499.md) · [`[2995, 2620]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2620.md)

</details>

<details>
<summary>Books 1201–1241 · [2995, 2745] to [3120, 2995]</summary>

[`[2995, 2745]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2745.md) · [`[2995, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2870.md) · [`[2995, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_2995_2995.md) · [`[3009, 2366]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3009_2366.md) · [`[3010, 2116]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3010_2116.md) · [`[3010, 2477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3010_2477.md) · [`[3013, 242]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3013_242.md) · [`[3020, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3020_226.md)

[`[3020, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3020_351.md) · [`[3020, 478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3020_478.md) · [`[3020, 851]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3020_851.md) · [`[3036, 2725]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3036_2725.md) · [`[3037, 853]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3037_853.md) · [`[3039, 2101]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3039_2101.md) · [`[3045, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3045_226.md) · [`[3045, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3045_476.md)

[`[3045, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3045_477.md) · [`[3113, 1749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3113_1749.md) · [`[3120, 226]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_226.md) · [`[3120, 351]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_351.md) · [`[3120, 352]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_352.md) · [`[3120, 374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_374.md) · [`[3120, 476]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_476.md) · [`[3120, 477]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_477.md)

[`[3120, 478]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_478.md) · [`[3120, 624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_624.md) · [`[3120, 874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_874.md) · [`[3120, 979]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_979.md) · [`[3120, 1104]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_1104.md) · [`[3120, 1498]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_1498.md) · [`[3120, 1499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_1499.md) · [`[3120, 1624]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_1624.md)

[`[3120, 1749]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_1749.md) · [`[3120, 1874]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_1874.md) · [`[3120, 2124]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2124.md) · [`[3120, 2249]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2249.md) · [`[3120, 2374]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2374.md) · [`[3120, 2499]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2499.md) · [`[3120, 2860]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2860.md) · [`[3120, 2870]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2870.md)

[`[3120, 2995]`](library/wing_1d_scroll/shelf_1_3d_volumes/book_3120_2995.md)

</details>

</details>

<details>
<summary>Shelf III: Reader Time-Dilation Cores · 1 book</summary>

[`[120]`](library/wing_1d_scroll/shelf_3_reader_hotspots/book_120.md)

</details>

<details>
<summary>Shelf VII: Synthesis &amp; Quenched Crystals · 13 books</summary>

[`[1, 1120]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_1_1120.md) · [`[2, 496]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_2_496.md) · [`[5, 1485]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_5_1485.md) · [`[7, 2987]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_7_2987.md) · [`[110]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_110.md) · [`[235]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_235.md) · [`[238]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_238.md) · [`[362]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_362.md)

[`[362, 868]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_362_868.md) · [`[1489, 1494]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_1489_1494.md) · [`[1611, 2216]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_1611_2216.md) · [`[2284, 770]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_2284_770.md) · [`[2861]`](library/wing_1d_scroll/shelf_7_synthesis_crystals/book_2861.md)

</details>

</details>

[Wing II · Folio catalog](library/wing_2d_folio/TOP_FOLIOS.md) · [Wing III · Codex catalog](library/wing_3d_codex/TOP_CODICES.md)

<!-- library-index:end -->

</details>

## Contents

**The system.** Begin with the rule, then follow what a finite seed can do.

- [**I. Transition model**](#i-transition-model): glyphs, gates, insertion and reversal
- [**II. One-dimensional dynamics**](#ii-one-dimensional-dynamics): the finite frontier and the `120` orbit
- [**III. Exhaustive 1D census**](#iii-exhaustive-1d-census): every one- and two-glyph seed
- [**IV. Higher-dimensional dynamics**](#iv-higher-dimensional-dynamics): [the square stream](#ivb-square-number-sequence), [the 3D cycle](#ive-codex-and-higher-dimensional-embeddings), [growth bounds](#ivf-extremal-volume-growth) and [the row-only boundary](#ivh-row-only-runs-are-pushdown-runs)

**The investigations.** What the catalog contains, what its measurements say, and where the model sits among related work.

- [**V. Empirical evaluation**](#v-empirical-evaluation): sequence coverage, prediction controls and search
- [**VI. Library construction and indexing**](#vi-library-construction-and-indexing): reproduction, CLI and catalog limits
- [**VII. Independent derivation and related work**](#vii-independent-derivation-and-related-work)
- [**Conclusion**](#conclusion) · [Acknowledgements](#acknowledgements)

---

## I. Transition model

### I.A. Glyph encoding and gate predicates

In one dimension, a glyph is an integer from 0 to 3,124. Read its five base-5 digits from least to most significant:

$$x = v + 5g + 25a + 125o + 625\omega.$$

The reader compares the current valence $v$ with the preceding valence $u$. At the left boundary the current glyph is its own neighbor. Both registers, `last_pass` and `last_fail`, start at the first glyph.

| Digit | Gate $g$: pass when… | Action $a$: on failure, insert… |
|---:|---|---|
| 0 | $v = u$ | The preceding glyph |
| 1 | $v \ge u$ | `last_fail` |
| 2 | $v \ne u$ | `last_pass` |
| 3 | $v$ and $u$ have the same parity | The current glyph $x$ |
| 4 | Both values are odd, or both are 2, or both are 4 | $(x + b + \omega + 1) \bmod 3125$, where $b$ is the preceding glyph |

On a **pass**, the reader saves $x$ in `last_pass`. On a **failure**, it computes the new glyph using the old registers, inserts it at $\min(r+o,L)$, logs that position, and saves $x$ in `last_fail`. Here $r$ is the reader index and $L$ the current length. In both cases the reader advances by one.

The distinction between a glyph and its valence matters. A gate sees only the low digit. An action can copy or add the entire instruction.

### I.B. Insertion and reversal

`110` decodes to $(v,g,a,o,\omega)=(0,2,4,0,0)$. Its contrast gate fails against itself. The synthesized glyph is $110+110+1=221$. Offset zero inserts it **before** `110`, so the reader encounters `110` again.

| State | Glyphs | Reader | Splice log | What happened |
|---|---|---:|---|---|
| Initial | `[110]` | 0 | `[]` | Both registers hold `110`. |
| After tick 0 | `[221, 110]` | 1 | `[0]` | Valences 0 and 0 failed contrast. |
| After tick 1 | `[221, 110]` | 2 | `[0]` | Valences 0 and 1 passed. The reader halted. |
| Rewind | `[110]` | 0 | `[]` | Position 0 was removed and the reader reset. |

```rust
use alexandria::Scroll;

fn main() {
    let initial = Scroll::from_glyphs(vec![110]);
    let mut scroll = initial.clone();
    assert_eq!(scroll.run(2), (2, true));
    assert_eq!(scroll.glyphs, [221, 110]);
    scroll.reverse_all();
    assert_eq!(scroll, initial);
}
```

The [Rust implementation](src/lib.rs) resets the reader, tick count, both registers, and visit counters. It needs the final tape **and** its splice log. The log alone contains no glyphs.

### I.C. Read stream, committed stream, and splice log

For the run above, the reader sees `110` twice. The final tape contains `110` only once.

| Record | Value | What it describes |
|---|---|---|
| Read stream | `[110, 110]` | The glyph under the reader before each decision. Its valence parity is `[0, 0]`. |
| Committed stream | `[221, 110]` | The glyph left behind at each advance. Its valence parity is `[1, 0]`. |
| Splice log | `[0]` | The position of the insertion. Passes leave no entry. |

In 1D, the committed stream is the processed prefix of the tape. At halt it is the entire tape. The log makes the seed recoverable from that tape, but neither the log nor the visit counts participate in a gate decision. **Recoverability and working memory are distinct properties.**

## II. One-dimensional dynamics

### II.A. Finite frontier

Let $U_t=L_t-r_t$ be the number of unread glyphs, including the current one. A pass increases $r$ by one and leaves $L$ alone. A failure increases both by one. After $t$ executed ticks, with $m$ splices and seed length $N$,

$$L_t=N+m,\qquad U_t=N+m-t=N-\text{passes}_t.$$

**A Scroll seeded with $N$ glyphs halts if and only if it completes $N$ passes.** A run that exhausts a chosen tick budget might be one pass away from halting, or it might never pass again.

From the processed prefix the reader needs only the preceding glyph $b_t$. Together with the last passing and failing glyphs $p_t$ and $f_t$, and the unread suffix $S_t$, this determines the next tick:

$$F_t=(b_t, p_t, f_t, S_t).$$

The offset is relative to the reader and clamped to the remaining length. Nothing consults the absolute tick, the older prefix, the visit counters, or the log. Even offset zero works: the inserted glyph becomes the next $b_t$.

For an alphabet of size $q$ there are at most $q^3\sum_{k=1}^{N}q^k$ nonempty frontiers. Compare them until the suffix empties or a frontier repeats. Equal frontiers have equal futures. A repeated live frontier cannot contain a pass between its two occurrences, since a pass would have shortened the suffix irreversibly.

From that point on, **every tick inserts one glyph**. The tape never repeats, but both the read stream and the committed stream repeat in finite blocks. The frontier bound gives a decision procedure; it grows exponentially with seed length.

### II.B. Exact period of the 120 orbit

Consider `[120]` followed by any finite suffix. Its gate is 4 and its valence is 0, so it fails against every neighbor. Its offset is zero. The reader keeps meeting the same `120`, while the preceding glyph changes on every tick:

$$b_0=120,\qquad b_{t+1}=(b_t+121)\bmod 3125.$$

Since $\gcd(121,3125)=1$, the output visits every glyph before returning to its starting value. The exact frontier period is **3,125**. The reader never consumes even the first glyph of the seed.

The read stream has period **one**. The committed stream has period **3,125**. A single period of the latter contains no repeated glyph, so the pair compressor finds no repeated pair. Yet one glyph generates the entire stream. The length of a generator and the length of a grammar inferred from its output can differ sharply.

### II.C. Formal guarantees

[Scroll.lean](proofs/Scroll.lean) models a deterministic local rule over a finite alphabet. It may pass or insert one glyph at any nonnegative offset clamped to the unread suffix. The generic theorems do not depend on Alexandria's five particular gates.

| Theorem | Guarantee |
|---|---|
| `rewind` | For any finite sequence of valid list insertions, deleting the logged positions newest first recovers the seed. Length increases by the log length. |
| `step_writes_once` | A live step leaves the tape unchanged or inserts once at or after the reader. The next backward neighbor is the glyph committed to the prefix. |
| `unread_mono`, `repeats` | Unread length never increases. The frontier eventually repeats, treating a halted state as stationary. |
| `cycle_never_halts`, `halt_or_periodic_frontier` | A live repeat precludes halting. Every run halts or has an eventually periodic frontier. |
| `periodic_read`, `halt_or_periodic_output` | On an infinite run, any fixed numeric observation of the current glyph is eventually periodic, as is the committed stream. |
| `orbit_120`, `return_120` | For the concrete 1D rule, the formula above holds at every tick, and the initial frontier returns exactly at multiples of 3,125. |

These are proofs of their mathematical models. They do not verify the Rust compiler, memory allocation, or the sparse storage implementation. The [tests](src/lib.rs), [census](examples/scroll_census.rs), and [Codex regression](examples/codex_growth.rs) exercise the implementation independently.

## III. Exhaustive 1D census

The census calls `Scroll::step` on the raw seeds. It compares all four frontier fields, including the complete unread suffix, not just a hash or a parity projection. It stops at the first repeat or halt, rewinds, and checks equality with a fresh `Scroll`.

| Seed length | Seeds | Halted | Live cycle | Latest halt | Longest frontier period |
|---:|---:|---:|---:|---|---|
| 1 | 3,125 | 2,507 | 618 | 6 ticks: `[362]` | 3,125: `[120]` |
| 2 | 9,765,625 | 7,415,881 | 2,349,744 | 23 ticks: `[270, 1249]` | 3,125: `[0, 120]` |
| **Total** | **9,768,750** | **7,418,388** | **2,350,362** | | |

The maxima are exact for these two seed lengths. They are not bounds for longer seeds. The [catalog summary](results/library.json) separately reports 3,931,506 distinct nontrivial terminal tapes from pairs. That is a count of outputs after deduplication, not a count of halting inputs.

## IV. Higher-dimensional dynamics

### IV.A. Hyperplane insertion and sparse representation

A $D$-dimensional Book has shape $(L_0,\ldots,L_{D-1})$. Its glyphs carry $2D+3$ base-5 digits: one valence, $D$ gates, one action, $D$ offsets, and one phase. The alphabet has size $5^{2D+3}$.

$$x=v+\sum_{d=0}^{D-1}g_d5^{d+1}+a5^{D+1}+\sum_{d=0}^{D-1}o_d5^{D+2+d}+\omega5^{2D+2}.$$

[Book\<D\>](src/hyper.rs) converts the flat address $t$ to a coordinate on each axis using the current shape:

$$r_d(t)=\left\lfloor\frac{t}{\prod_{j>d}L_j}\right\rfloor\bmod L_d.$$

Each gate compares the current valence with its neighbor one step back on that axis, or with itself at coordinate zero. The first failing axis $d$ determines the insertion position $\min(r_d+o_d,L_d)$. The reader advances by **one** regardless of the number of cells added.

| Model | Insertion along axis 0 | Cells added |
|---|---|---:|
| 1D Scroll | A glyph | $1$ |
| 2D Folio | A row | $L_1$ |
| 3D Codex | A plane | $L_1 L_2$ |
| $D$-dimensional Archive | A hyperplane | $\prod_{j=1}^{D-1}L_j$ |

For a splice on any axis $d$, the number of flat addresses remaining increases by $\prod_{j\ne d}L_j-1$. Unlike the 1D unread suffix, those addresses need not refer to cells the reader has never visited.

The sparse representation stores spans per axis, with birth ticks to resolve intersections, and point overrides for nondefault seed cells. Reversal removes slices in reverse order, shifting overrides back. The guarantee of interest is the original shape and cell values, not identical internal span boundaries.

The two Rust engines also differ in action 4. With $c=(x+b+\omega+1)\bmod3125$, `Scroll` inserts $c$, whereas `Book<D>` inserts $(x+c+1)\bmod 5^{2D+3}$. The 1D census uses `alexandria::Scroll`, not `hyper::Book<1>`. Both 1D rules satisfy the finite-frontier argument. The 2D construction below never uses action 4.

### IV.B. Square-number sequence

Growth alone is insufficient evidence of a difference in behavior. The Scroll beginning with `120` grows forever while reading a constant. A stronger test is to exhibit a sequence of reads that no Scroll can sustain.

Consider this Folio, with rows and columns numbered from zero:

```text
  34   895
6436    34
```

The names below describe the roles of three ordinary glyphs in this seed. They are not additional instructions. The digits are $(v,g_0,g_1,a,o_0,o_1,\omega)$, with the vertical gate first.

| Glyph | Digits | Effect in this run |
|---|---|---|
| `34` · blank | `(4,1,1,0,0,0,0)` | Both dominance gates pass. `last_pass` becomes `34`. |
| `895` · row trigger | `(0,4,0,2,1,0,0)` | Gate 4 always fails at valence 0. Insert a row of `last_pass` immediately below. |
| `6436` · marker | `(1,2,2,1,0,2,0)` | The blank above differs. At the left boundary the horizontal neighbor is the marker itself. Contrast fails; insert a column of `last_fail` at column 2. |

Only the marker has odd valence. Neither insertion creates a new kind of glyph: both copy a register **before** the failing glyph replaces `last_fail`.

At tick $t$ the flat address is $t$. With current width $w$, the reader is at $(\lfloor t/w\rfloor,t\bmod w)$. The width used at the next tick includes any column just inserted.

| Tick | Address as (row, column) | Read | Effect | Shape after |
|---:|---|---:|---|---|
| 0 | `(0,0)` | 34 | Pass | 2 × 2 |
| 1 | `(0,1)` | 895 | Insert a blank row at 1 | 3 × 2 |
| 2–3 | `(1,0)` through `(1,1)` | 34 | Pass | 3 × 2 |
| 4 | `(2,0)` | 6436 | Insert a column of `895` at 2 | 3 × 3 |
| 5 | `(1,2)` | 895 | Insert a blank row at 2 | 4 × 3 |
| 6–8 | `(2,0)` through `(2,2)` | 34 | Pass | 4 × 3 |
| 9 | `(3,0)` | 6436 | Insert a column of `895` at 2 | 4 × 4 |
| 10 | `(2,2)` | 895 | Insert a blank row at 3 | 5 × 4 |

The decisive transition is **4 to 5**. The flat address increases, but the reader moves from row 2 back to row 1. Without the width change, address 5 would have been `(2,1)`, a blank. Instead it lands on the newly inserted trigger. That trigger moves the original marker down one row.

### IV.C. Nontermination and aperiodicity

Immediately before tick $n^2$, for every $n\ge2$, the following conditions hold:

1. The shape is $(n+1)\times n$.
2. `last_pass` is `34` and `last_fail` is `895`.
3. Row $n-1$ is blank. The marker occupies $(n,0)$.

The first four reads establish these conditions for $n=2$. At address $n^2$, the reader encounters the marker and inserts column 2. The width is now $n+1$, so

$$n^2+1=(n-1)(n+1)+2.$$

The next read is therefore at $(n-1,2)$, precisely on the inserted `895`. Its blank row enters at row $n$, shifting the marker to $(n+1,0)$ and restoring the two registers. The reader crosses the remaining blanks of row $n-1$ and the new blank row. The next address is $(n+1)^2$. All three conditions recur with $n+1$ in place of $n$.

Thus for the glyph $x_t$ read before the gates run,

$$ (x_t\bmod 5)\bmod 2 = 1 \quad\Longleftrightarrow\quad t=n^2\text{ for some integer }n\ge2. $$

Suppose a positive period $p$ held from some point onward. Choose a square beyond that point with $2n+1>p$. Then $n^2+p$ falls strictly between consecutive squares, so its bit is `0` while the bit at $n^2$ is `1`. This contradicts periodicity.

**The separation concerns the same observation in both dimensions.** It does not compare the final contents of a tape with a time series from a grid. In 1D, `periodic_read` applies to any fixed function of the glyph, including valence parity. In 2D, the parity alone already rules out eventual repetition.

- **All ticks.** [Folio.lean](proofs/Folio.lean) models the three glyphs as tiles on a dense grid. It proves the invariant (`ready`), continued availability of a cell (`never_halts`), the exact marker times (`square_stream`), and `not_eventually_periodic`. The proof specializes the gates and copy actions to these tiles. It does not verify the Rust decoder or sparse storage.
- **First million ticks.** [The Rust experiment](examples/folio_squares.rs) runs the ordinary sparse Folio once. Its observer checks every glyph: `6436` at the specified squares, `895` at tick 1 and one tick after each marker, `34` otherwise. It counts **998 markers**, checks the final shape **1,001 × 1,000**, then reverses the run and checks all four seed cells.

### IV.D. Mechanisms of emergence

| Layer | Supplied by the model or experiment | Consequence in the Folio |
|---|---|---|
| Instruction | Base-5 decoding, five predicates, boundary convention, axis priority | The same contrast predicate passes vertically and fails horizontally at the marker. |
| Memory | Two registers and actions that copy their contents | A failure at tick 1 determines the contents of a column inserted at tick 4. |
| Geometry | Uniform row or column insertion, nonnegative offsets, clamping | The inserted column redirects the reader to a trigger, which moves the marker away. |
| Time | One increment per tick, interpreted in the current shape | Successive returns to the same marker are separated by 5, 7, 9, … ticks. |
| Observation | Valence parity sampled before each decision | The return times remain distinguishable using only one bit. |

The seed and the addressing convention are supplied. The schedule is derived. No gate tests for a square, and no transition consults the expected sequence. The changing width participates in the next decision; the observer, the grammar analyzer, and the catalog do not.

### IV.E. Codex and higher-dimensional embeddings

The 3D version begins with a $2\times2\times2$ cube. Its two planes, in order, are:

```text
   154   16975        154   154
157176     154        154   154
```

The first plane encodes the Folio with an additional leading equality gate and a zero offset on that axis. The raw IDs change because the action and offset digits move. The second plane is blank.

For general $D\ge2$, place the Folio on the last two axes of a side-two hypercube, with all leading coordinates zero. Give each extra axis an equality gate and zero offset. If the current Folio has height $h$ and width $w$, `never_halts` gives $t<hw$. The address formula therefore sets every leading coordinate to zero. Those gates pass against the glyph itself. The final two coordinates, gate decisions, and copied registers agree with the Folio, and each inserted hyperplane restricts to the corresponding row or column. This preserves the embedding by induction.

The [Rust example](examples/folio_squares.rs) reaches shape `[2, 1001, 1000]` in 3D after a million reads, with the same **998 markers** as in 2D. The regression also checks 4D–8D and 12D. The embedding is a mathematical corollary of the 2D invariant, not a separate Lean verification of `Book<D>`. It establishes persistence of the stream, not a strict increase in computational power at each dimension.

#### Fixed-seed three-axis growth

The separate seed `[31321, 802934, 125300, 0, 0, 0, 0, 0]` begins as a $2\times2\times2$ Codex. After eight reads, its next three ticks repeat forever: read `808312` and insert on axis 0 at index 3; read `125300` and insert on axis 2 at index 1; read `125300` and insert on axis 1 at index 5. At each cycle boundary, after $8+3k$ reads, the shape is exactly `[4+k, 6+k, 3+k]`.

[Codex.lean](proofs/Codex.lean) models the dense 3D transition rules, checks the warm-up from the seed, and proves this cycle by induction. Its `cycle_volume_lower_bound` theorem gives at least $(k+3)^3$ logical cells at every cycle boundary. `volume_upper_bound_from` shows that, because each read inserts at most one plane, any grid with side lengths summing to $S$ holds at most $(S+t)^3/27$ cells after $t$ reads; `cycle_volume_tight` pins this seed between $(t+1)^3/27$ and $(t+6)^3/27$ at $t=8+3k$, so no Codex grows faster to leading order. This is a cubic logical-volume growth result for one fixed 3D seed; against the $O(t^2)$ area ceiling for any fixed 2D seed, it establishes a volume-growth hierarchy, not a difference in computational universality.

The [Rust regression](examples/codex_growth.rs) independently checks every read, splice axis, and insertion index through 10,000 reads, then reverses the run. It reaches shape `[3335, 3336, 3334]`, or **37,092,617,040 logical cells**. This is not a claim about allocated memory: the Rust `Book` stores the large volume sparsely. The Lean proof covers its dense mathematical model, not the Rust implementation.

### IV.F. Extremal volume growth

The embedding leaves the extra axes fixed. A separate construction measures the effect of expanding them.

**Claim.** Fix the initial **cell count** $N\ge1$, not the side length. Allow any rectangular seed of that volume. For $D\ge2$ and $0\le t\le N$, write $t=q(D-1)+r$ with $0\le r<D-1$. The exact maximum number of cells after $t$ ticks is

$$V_D(N,t)=N(q+2)^r(q+1)^{D-1-r}.$$

In particular, $V_2=N(t+1)$ and $V_3=N(1+\lfloor t/2\rfloor)(1+\lceil t/2\rceil)$. The 1D maximum is $N+t$, attained by any seed beginning with `120`.

**Upper bound.** Let $s_i$ be the number of insertions along axis $i$. The final volume is $\prod_i(L_i+s_i)$, with $\prod_i L_i=N$ and $\sum_i s_i\le t$. For an upper bound, allow all $t$ increments to be allocated freely.

1. Choose an axis with the fewest increments $c$. If its initial length is $a$ and another axis has length $b$ and $d\ge c$ increments, concentrating both initial lengths on the first axis cannot reduce the product:

   $$(ab+c)(1+d)-(a+c)(b+d)=(b-1)(ad-c)\ge0.$$

   Repetition reduces the optimization to initial lengths $(N,1,\ldots,1)$.
2. Move all $c$ increments off the length-$N$ axis onto any other axis with $d$ increments. The product of those two lengths changes by $c(N-1-d)\ge0$ since $c+d\le t\le N$ when $c>0$.
3. Balance the remaining $D-1$ lengths. Moving one unit from length $u$ to length $v$ increases their product by $u-v-1$ whenever $u\ge v+2$. Thus the optimum has $r$ lengths of $q+2$ and the rest of $q+1$.

**Attainment.** Use shape $(1,\ldots,1,N)$. At position $k$, choose $d=k\bmod(D-1)$ and store the glyph

$$x_k=4\cdot5^{d+1}+5^{D+2+d}.$$

Its valence is zero. Only axis $d$ fails, and its offset is one. The new slice enters at coordinate 1, leaving the seed line at coordinate 0 untouched. The reader therefore reaches the next original glyph. The insertions cycle through the first $D-1$ axes, attaining the bound at **every** tick through $N$ with one seed.

| Dimension | Shape after 64 ticks from 64 cells | Logical cells |
|---:|---|---:|
| 2 | `[65, 64]` | 4,160 |
| 3 | `[33, 33, 64]` | 69,696 |
| 4 | `[23, 22, 22, 64]` | 712,448 |
| 8 | `[11, 10, 10, 10, 10, 10, 10, 64]` | 704,000,000 |

This is a finite-time volume bound, not a statement about an infinite trajectory, information density, or memory consumption. The [Rust construction](examples/hyper_growth.rs) checks the original read order, the volume formula, and recovery of the seed. The bound above is a direct argument, not a Lean theorem.

### IV.G. Local gate equivalence

The [wing sweep](src/wing_sweep.rs) and [generator search](src/query.rs) share `HyperGlyph::canonical_id`. For a fixed valence, a gate's five possible answers form a five-bit mask. The representative uses the lowest gate number with the same mask on each axis. It drops the phase unless action 4 reads it. If all gates always pass, it drops the action and offsets but **retains the passing gates**.

There are four distinct masks per valence. Of the $5\cdot4^D$ valence-and-mask combinations, exactly one passes everywhere. Each remaining combination has $5^D$ offset choices and nine action/phase choices. The number of representatives is therefore

$$1+(5\cdot4^D-1)\cdot9\cdot5^D.$$

| Dimension | Raw glyphs | Local representatives |
|---|---:|---:|
| 1 | 3,125 | 856 |
| 2 | 78,125 | 17,776 |
| 3 | 1,953,125 | 358,876 |
| 4 | 48,828,125 | 7,194,376 |

[Rust tests](src/hyper.rs) check all 2,034,375 raw glyphs in dimensions 1–3, including 30,093,750 axis/neighbor comparisons. They check idempotence and the action, offsets, and phase whenever relevant.

**Equal gates do not imply equal runs.** Glyphs `230` and `225` have the same gate mask at valence 0. But action 4 adds the raw ID. `[1, 230]` synthesizes `232` and halts at tick 3; `[1, 225]` synthesizes `227` and halts at tick 5. This reduction preserves local decisions, not trajectories. The exact census never uses it.

### IV.H. Row-only runs are pushdown runs

The square seed shows that a Folio can produce a stream no Scroll can sustain. It does not answer how much a Folio can compute. To locate the difficulty, first remove the very operation that made tick 5 possible: a column insertion.

#### IV.H.1. Before the first column

Until the first column insertion, the width stays fixed. Every inserted row is uniform, because it is newer than every original column. The reader moves forward through rows, and a new row lands at $\min(r+o_0,H)$, at most four rows past it. For a fixed finite seed, what remains relevant has the form of a pushdown machine:

- **Finite control:** the row above, the current row, the column, `last_pass`, and `last_fail`.
- **Stack:** the rows not yet reached. A step inspects and changes only the top four entries.

[`RowOnlyFolio`](src/universal.rs) implements this reduction and is tested beside `Book<2>` on 4,000 seeds, comparing reads, halts and the first column insertion. [`RowOnly.lean`](proofs/RowOnly.lean) proves the stack-window bound and constructs a finite table whose rules preserve halting and first-column reachability in the finite-seed Lean model.

[`RowOnlyWindow.lean`](proofs/RowOnlyWindow.lean) connects that table to a four-symbol window machine; [`WindowPushdown.lean`](proofs/WindowPushdown.lean) compiles the latter to an ordinary pushdown machine. Finally, [`RowOnlyDecision.lean`](proofs/RowOnlyDecision.lean) connects the construction to the finite pushdown reachability procedure in [`Pushdown.lean`](proofs/Pushdown.lean). For a finite seed of positive width and height, it proves that the resulting Boolean decides whether the Lean model halts before any column insertion, and separately whether it reaches a first column insertion. The construction establishes decidability, not a practical search: its explicitly enumerated rule table is enormous.

The Lean model is not linked to the Rust engine. In particular, its natural-number synthesis differs from Rust's wrapping addition for sufficiently large raw glyph IDs. The decision theorem concerns this restricted mathematical model; it does not settle universality once columns are allowed.

#### IV.H.2. When the reader wraps

What does a column change? At row $r$, inserting one cell into every row moves the next flat address back by $r$ cells relative to the old grid. [`Wrap.lean`](proofs/Wrap.lean) proves the landing position: in width $w+1$, the reader lands $q$ rows up, at column $c+1+q(w+1)-r$, for the unique $q$ that puts the column in range.

When it remains on the same row, a right-side insertion can trap it in a re-read loop. A [test](src/universal.rs) checks this under the stronger condition that every splice since entering the row came from that row and inserted no row at or above it; the test covers 5,000 random seeds, not a proof of every such run. If it wraps into a previous row instead, the result can be productive: the square marker uses an offset of 2. Restricting column offsets to zero would exclude that construction.

For a wrap landing one row up, [`rereads_new_column`](proofs/Wrap.lean) proves that the landing column is at or to the left of the *unclamped* position $c+o_1$ exactly when $w+2\le r+o_1$. If $c+o_1\le w$, that position is the inserted column; reaching it later still depends on what happens between the landing and that column. The comparison depends on the cross-axis difference $w-r$: a column insertion increases it, while a row inserted above a persistent marker decreases it. That suggests a threshold-tested counter, but a threshold alone does not provide a complete counter machine.

The square family illustrates the difference. Widen the seed to $h\times w$: `34` everywhere, `895` at $(0,1)$, and `6436` at $(h-1,0)$. After the first row insertion the marker is at row $h$, so $d=w-h$. A [test](src/universal.rs) checks every $2\le h\le7$, $2\le w\le9$ with $d\ge-2$ for 3,000 reads, then reverses each run:

- **$d \ge 1$:** every later splice is a column at index 2, fired from column 0. No row is ever inserted again. The loop is a pure pump.
- **$-2 \le d \le 0$:** column and row splices alternate. Every column fires from column 0 with $w-r=d$ exactly, so the difference is held fixed, as in the square seed.

The tested family has a threshold, but the $d\ge1$ side is absorbing: it does not return to the alternating regime. Runs with $d\le-3$ can wrap more than one row and are outside this test.

#### IV.H.3. Writing a Boolean circuit into a Folio

The key to a writable bit is to keep the *address* fixed relative to an instruction, not to a column number. Put the current value immediately to the left of the instruction. Insert a new column between them and the old value survives, but the next instruction in that same seed column sees the replacement.

The [circuit example](examples/folio_circuit.rs) uses three glyphs: `190`, `192` and `194`. Their valences are 0, 2 and 4, representing false, true and an empty slot. All three pass vertical parity on this even-valued grid. Horizontal contrast gives the instruction its two cases:

- **Different value:** pass. Neither the slot nor `last_fail` changes.
- **Same value:** insert `last_fail` immediately before the instruction and put the instruction itself into `last_fail`. This exchanges the logical slot and the register. The incoming value must differ from the outgoing one, or the test would fire again.

The reader backs up after a column insertion. Left padding keeps it on the same row; the intervening cells pass again, the new value passes against the old one, and the instruction now passes against the replacement. No host code chooses the next write.

Six tests copy a bit onto two wires. Eight implement NAND. Both use fresh false and true slots and restore the empty register. [`Exchange.lean`](proofs/Exchange.lean) checks those two programs on every Boolean input **in the abstract exchange model**. The Rust tests separately run NAND and a circuit of three copies and four NANDs computing XOR on all four input pairs. A true output passes and halts; a false output inserts to its right, returning the reader to the same test. The tests check repeated visits and reverse each finite run.

**The circuit is finite.** Each test occupies a seed row. This gives a way to compose gates, not a way to manufacture and reuse an unbounded instruction stream.

**A loop can exit on its own output.** In the [right-edge experiment](examples/folio_squares.rs), start with rows `[1, 50]` and `[x, 63000]`. The writer inserts immediately before itself. It reads the last output as its new left neighbor, and its equality test passes once that neighbor has valence zero. With `x = 41` it writes `63547, 64553, 65559, 63440`; with `x = 43` it writes `63549, 64555`. A third row `[10, 34]` reads either word in order and halts. Change `10` to `33` and the first word triggers repeated insertions during the test while the second still passes. The loop reuses one instruction, but the valence advances by one modulo five: this is a bounded countdown.

#### IV.H.4. Reading a growing word twice

Start with $k$ rows of $k$ blanks (`34`), then one row containing any $k-1$ bits (`3335` or `3337`) followed by `3124`, for $k\ge2$. At tick $n^2$, for every $n\ge k$, the shape is $(n+1)\times n$. The reader is back at the start of the bottom row.

- **Append.** The bits pass against the row above and against one another. At $n^2+n-1$ the writer synthesizes another copy of the last bit immediately before itself. In width $n+1$ the next address is $(n,0)$.
- **Replay.** The old word passes again. The new bit sees itself above, fails vertical contrast and inserts a row of `3124` at row $n$. One last pass on that row brings the reader to the displaced word at $(n+1)^2$.

[`read_twice`](proofs/Rescan.lean) proves in the [dense Folio model](proofs/OneWay.lean) that every old bit at column $c<n-1$ is read at both $n^2+c$ and $n^2+n+c$. This includes all previous appends, not just the seed. The [Rust test](examples/folio_squares.rs) checks every read and write through tick 1,023 for all 62 words of lengths one through five and reverses each run.

**The reader goes back arbitrarily far. The writer does not.** Two inputs with the same length and last bit produce exactly the same appends. The earlier bits survive and are read, but cannot affect this writer.

#### IV.H.5. Letting a write choose the next instruction

The [dispatcher](examples/folio_dispatch.rs) gives each of three states a queue of destinations and a permanent transition at the end. Start in A with queues `A: C A B`, `B: C B`, `C: A B A` and permanent transitions `A → B → C → A`. The reader follows `A C A A B C B B C A B C A`. When it returns to A the first time, it takes A's **second** entry. Nothing outside the Book advances a queue.

For state $v=1,2,3$, encode a queued destination as `[letter, 1560+v, 1550+v]` and the permanent one as `[letter, 1525+v]`. Put $k$ rows filled with the starting state above this program of width $k$. The three letters `31789`, `47414`, `63039` have identical gates and valence. Only their synthesis digit differs.

1. **Select.** The row above the program selects writers by vertical equality. An inactive writer inserts a row below the program. An active one copies `last_pass` into a column immediately before itself. The spacer in a queued entry fails vertically, preserving the letter in `last_pass`.
2. **Decode.** If the writer fires at $n^2+c$, the reader reaches the inserted letter at $n^2+n+c$. The letter fails against itself and synthesizes a row of `32871`, `48497` or `64123`. Its valence selects A, B or C at the next square.
3. **Consume or repeat.** The inserted letter separates a queued writer from its equal-valued spacer, so horizontal contrast now passes. The permanent writer still fails against valence four. The same physical instruction can fire again across a growing word.

[`Dispatch.lean`](proofs/Dispatch.lean) checks the local gates, fills and revisit arithmetic, not the full queue simulation. The Rust tests compare the writes with an independent queue model and reverse the runs. They cover the interleaved example and all 27 permanent transition tables from each starting state.

**These queues do not refill.** Only finitely many one-shot entries can fire, and a run using only the permanent transitions follows a three-state map.

**A separate construction refills one slot.** Start with three rows of `[4, 4, 4]` and one of `[1211, 8129, 889]`. At tick 10, `8129` copies `1211` two columns ahead, to column 3. The wrap lands on that new column one row up. At tick 11 it synthesizes a row of `3635`, disabling the producer. At tick 19 the **inserted** `1211` fires against `889` and writes `3313` before itself. At tick 23 that new glyph restores `8129` from `last_fail` as the control row. The producer fires again at tick 26.

The [test](examples/folio_dispatch.rs) checks 16 cycles and reverses them. Each cycle leaves another `3313, 1211` pair behind, but only one instruction is pending at a time. This does not yet replenish the dispatcher's queues.

#### IV.H.6. What remains open

An attempt to combine the rescan with bit-dependent writing replaces the second bit of a four-column seed with `1242`, while keeping the final bit `3335` and writer `3124`. Changing only the first bit selects a different path: with `3335`, `1242` inserts `2696`, and a later `3124` writes `5821`; with `3337`, `1242` passes and the writes by `3124` remain `3335` through tick 255. A [test](examples/folio_squares.rs) checks both traces and reverses them. This is finite bit-dependent behavior, **not reusable feedback**: the first path disrupts the square-scan construction, and the later `3124` need not be the original writer.

There is a separate limitation on counters built from *persistent seed markers*. [`Universal.lean`](proofs/Universal.lean) proves that insertion never decreases the distance between two seed cells along an axis, nor the distance from a seed cell to that axis's far boundary. Thus the rows below one such marker, or the spacing between two of them, cannot be incremented and decremented as ordinary counters. This does not rule out encodings using newly inserted cells, other geometric relationships, or a different simulation altogether.

**A proposed two-generation synthesis cycle cannot work.** In 2D, when the current ID is below 78,125, synthesis adds between 1 and 3,125 modulo 78,125, regardless of the back neighbor. [`Generational.lean`](proofs/Generational.lean) proves in a natural-number model that one to 24 consecutive synthesis operations cannot return to the starting glyph, even with different neighbors. This rules out the proposed alternating pair of synthesized lineage symbols; it does not rule out longer cycles, copied glyphs, or generational computation in general. A [Rust regression](src/universal.rs) checks the arithmetic on examples and reverses a two-splice engine run. The Lean model is not formally linked to Rust; larger raw IDs can cause Rust's addition to wrap.

No construction of a counter machine, tag system, or two-stack machine exists here. Sweeping small seeds cannot settle the question. A $2\times2$ Folio restricted to $o_1=0$ already has about $6\times10^{16}$ seeds, and no finite run shows either universality or its absence.

The [`neighbors`](examples/neighbors.rs) example lists every one-digit mutation of the proven seeds and groups the mutants by local representative. It reverses every run to its seed and compares splice logs over 10,000 reads.

- **Folio:** 112 mutants. 73 reproduce the seed's splice log exactly. All five halting mutants change cell 2, the marker.
- **Codex:** 288 mutants. 220 reproduce the splice log exactly, and none halts. Four groups of mutants share a representative but differ in their runs. Changing $g_0$ from 4 to 3 in cell 0 gives the same representative as the seed glyph, yet axis 0 stops growing at 2.

## V. Empirical evaluation

The following results come from the **8,026,833-entry index** associated with the checked-in [Atlas](ATLAS.md). The indexed bits are valence parities of the resulting glyphs in 1D and of axis-span fills in higher dimensions. **They are not the pre-gate read stream used in the proofs.**

This snapshot predates the correction to always-passing representatives. The original reduction mapped `9` to `4`: `[0, 9]` passes unchanged, whereas `[0, 4]` splices. Rebuilding can change the sampled wings and their results. The 1D census and 2D construction are independent of this index.

### V.A. Window coverage and prefix controls

The [benchmark](examples/benchmarks.rs) found **4,096 of 4,096** possible 12-bit windows and **49,447 of 65,536** possible 16-bit windows anywhere in the recorded strings. A missing window is absent from this index; it has not been proved impossible.

For each of the 256 elementary cellular automata, start with one live cell and read the center column, including the initial `1`. Search only at the **start** of an indexed string. Many rules give the same trace, so count both rules and distinct traces. As a control, count every possible prefix of the same length beginning with `1`.

| Length | Rules matched | Distinct traces matched | Control prefixes matched |
|---:|---:|---:|---:|
| 12 | 256 / 256 | 35 / 35 (100%) | 1,955 / 2,048 (95.46%) |
| 16 | 237 / 256 | 25 / 35 (71.43%) | 7,508 / 32,768 (22.91%) |

At 16 bits, distinct center traces occurred as prefixes **3.12 times as often** as uniformly weighted control strings. This is a comparison of two finite sets. It does not show that a Book implements the corresponding automaton or predicts its next bit.

### V.B. Four-bit continuation prediction

For each visible prefix, every index record long enough to include four more bits casts one vote for its continuation. Repeated records carry repeated weight. A unique plurality supplies the prediction; a tie or missing prefix produces no answer. The vote table is built without the automaton traces.

The [benchmark](examples/benchmarks.rs) scores each distinct **complete** center trace once. All four withheld bits must match. The controls repeat the last four visible bits or extend the last visible bit four times.

| Visible bits | Scored traces | Index correct | Repeat last four | Extend last bit |
|---:|---|---:|---:|---:|
| 12 | All 35 | 21 | **22** | 10 |
| 12 | 32 answered | **21** | 20 | 10 |
| 16 | All 35 | **24** | **24** | 9 |
| 16 | 25 answered | **24** | 21 | 9 |

At 16 bits the index answers 25 of 35 cases and gets 24 right. Repetition gets 21 of those same 25 right, then recovers three more among the ten abstentions. **Across all targets, the index loses at 12 bits and ties at 16.** The enrichment in prefix coverage does not establish a general prediction advantage.

### V.C. Composition and inverse search

- **Composition.** `compose_pipeline` concatenates 1D seeds and runs one reader across the seams. The registers persist. A run may also get stuck before a seam, as the `120` family demonstrates.
- **Self-query.** `native_self_query` prepends `[0]` to the stored seed prefix of each halted 1D entry. Of 5,413,966 entries, 487,244 passed without insertion and 4,926,722 spliced. The index stores at most four seed glyphs.
- **Exact lookup.** [`bit_matches`](src/query.rs) checks every requested bit, including windows spanning several packed words. Each hit identifies the first zero-based offset in that record and the observation: terminal glyph parity in 1D, axis-span fill parity in 2D/3D. Neither is a reader trace.
- **Replay.** `hit.replay(None)` checks an inline seed against the recorded tick count, halt status, cell count and entire stored bit string. For longer 2D/3D seeds load `WingSeeds` once from the same build's `results/hyper_wings.json` and call `hit.replay(Some(&wings))`. The link is the record's ordinal within its dimension; preserve the original index order. A longer 1D prefix alone is not a generator.
- **Generator lookup.** `find_compressed_generator` skips incomplete and non-reproducing inline candidates. Its fallback runs two-glyph prefixes followed by two local representatives for up to 160 ticks.
- **Reader search.** [`search_traces`](src/query.rs) runs complete seeds and returns the first matching event window per seed. For example, this finds an insertion whose new glyph differs from the writer and is read from the inserted plane on the next tick:

  ```rust
  let hits = search_traces([2, 2], wings.cubes::<2>(2), 4, 2, |w| {
      w[0].splice.is_some_and(|s| {
          s.fill_id != w[0].glyph && w[1].glyph == s.fill_id
              && w[1].coords[s.axis] == s.insert_idx
      })
  });
  ```

  Here `4` is the read horizon and `2` is the window length. On the local snapshot, `[9960, 49256, 58067, 56164]` writes `11132` into row zero at tick 0 and reads it at tick 1. A match witnesses that window, not a permanent property of the run.
- **Inverse search.** [The 1D solver](src/inverse.rs) searches for a prefix program fitting the requested output slice. Five constant-output tasks each fit both training pairs, and all ten runs rewound exactly. This is training fit, not held-out accuracy or a requirement that the program halt.

### V.D. Structure and expansion

The [1D analyzer](src/lib.rs) links each glyph to its first identical occurrence at least two positions ahead. In `[a, b, c, b, a]` with distinct glyphs, the link `(0,4)` strictly contains `(1,3)`. That counts as one nested pair of *directories*. The reader never follows these links. The dimension score uses mean link span; curvature averages $4-\deg(u)-\deg(v)$ over adjacent and directory edges.

The grammar analyzer greedily replaces the most frequent repeated nonoverlapping pair with a fresh symbol. It reports the number of substitution rules $k^*$ and the residual length $L^*$, stopping at 128 rules. These quantities describe this compressor, not the shortest possible program for the sequence.

The [higher-dimensional analyzer](src/hyper.rs) examines axis spans rather than the entire cell graph. A directory can start only at a span with action 3 or valence 0 or 4, and only matching fills 2 to 31 spans ahead qualify. These choices affect the score and therefore which seeds survive a search. They cannot affect the trajectory of a fixed seed.

The scores are search features, not measurements of physical dimension. The benchmark's four RNA examples likewise compare encoded strings by feature distance; they do not test folding or biological prediction.

The snapshot's largest halted expansion ratios were **11.50×** in 1D (2 glyphs to 23 cells) and **56.67×** in 2D (9 to 510). These are cell-count ratios. They do not account for the log, the rule interpreter, or the bytes required to store a seed.

## VI. Library construction and indexing

### VI.A. Reproducing the results

The proofs and the runs can be checked without building the catalog. From the repository root, with Rust and Cargo:

```powershell
cargo run --release -- inspect 270 1249 --ticks 23
cargo test --all-targets
cargo run --release --example scroll_census
cargo run --release --example folio_squares
cargo run --release --example folio_circuit
cargo run --release --example folio_dispatch
cargo run --release --example codex_growth
cargo run --release --example hyper_growth
```

The first command inspects a longest-halting pair: 23 ticks, 23 glyphs, 21 insertions. The remaining commands run the regression tests, the exhaustive 1D census, the square-stream experiment, the XOR circuit, the three-state dispatcher, the fixed-seed 3D cycle, and the volume construction in 2D–8D. The census and million-read experiments are larger runs; a test suite is not a substitute for them.

With [Elan](https://github.com/leanprover/elan) installed, the [toolchain pin](lean-toolchain) selects Lean 4.37.1. These proofs import only `Init`:

```powershell
lean .\proofs\Scroll.lean
lean .\proofs\Folio.lean
lean .\proofs\Codex.lean
lean .\proofs\RowOnly.lean
lean .\proofs\Wrap.lean
lean .\proofs\Universal.lean
lean .\proofs\Generational.lean
lean .\proofs\Exchange.lean
```

The rescan, dispatcher and row-only decision proofs import local modules. To check them without placing generated files beside the sources:

```powershell
New-Item -ItemType Directory -Force .\target\lean | Out-Null
lean -R proofs -o .\target\lean\OneWay.olean .\proofs\OneWay.lean
$env:LEAN_PATH = "$PWD\target\lean"
lean -R proofs .\proofs\Rescan.lean
lean -R proofs .\proofs\Dispatch.lean
lean -R proofs -o .\target\lean\Pushdown.olean .\proofs\Pushdown.lean
lean -R proofs -o .\target\lean\WindowPushdown.olean .\proofs\WindowPushdown.lean
lean -R proofs -o .\target\lean\RowOnly.olean .\proofs\RowOnly.lean
lean -R proofs -o .\target\lean\WindowDecision.olean .\proofs\WindowDecision.lean
lean -R proofs -o .\target\lean\RowOnlyWindow.olean .\proofs\RowOnlyWindow.lean
lean -R proofs .\proofs\RowOnlyDecision.lean
```

The [Atlas](ATLAS.md), [Scroll alphabet](library/wing_1d_scroll/ALPHABET.md), [Folios](library/wing_2d_folio/TOP_FOLIOS.md), and [Codices](library/wing_3d_codex/TOP_CODICES.md) are available without a build. The index used by the catalog queries below is a separate, substantially larger workload.

### VI.B. Building the index

**`build` replaces the generated `library/` tree, the Atlas, and result files.** Run it in a clean checkout if you want to retain the snapshot. The [1D sample](results/library.json) is tracked; the binary index and full wing export are generated locally.

The README's expandable Scroll index is regenerated by `build`. After editing the library files separately, run `cargo run -- readme-index`; use `cargo run -- readme-index --check` to check whether the index is current.

```powershell
cargo run --release -- build
cargo run --release -- query --dim 2 --min-nested 100 --max-kappa -5.0 --limit 10
cargo run --release -- query --dim 3 --limit 3
cargo run --release --example benchmarks
cargo test --release --lib query::tests::replay_local_catalog -- --ignored --nocapture
```

The [builder](src/main.rs) enumerates raw singletons and ordered pairs in 1D, then samples longer seeds. In 2D and 3D it starts from active one-cell representatives and samples larger cubes. The beam holds up to 256 candidates. Search can stop after three sizes without improvement or at a size cap. The seed execution is deterministic; the search uses seeded proposals and depends on thread count.

| Wing | Snapshot result | What the reported size means |
|---|---:|---|
| 1D Scroll | 1,255 curated classes | First of three lengths without improvement: 6 |
| 2D Folio | 118,795 retained records | Side cap: 16 |
| 3D Codex | 67,519 retained records | Side cap: 12 |

`--max-len` limits the 1D search (default 24). `--horizon` limits stored bits for unfinished runs (default 256) and affects the 1D rollout budget. A budget-exhausted run is not a proof of nonhalting.

The [CLI](src/main.rs) exposes isolated sweeps through `build --dim D` for dimensions 2–8. They do not extend the index. The [sweep](src/wing_sweep.rs) enumerates the raw alphabet first: **48,828,125** glyphs in 4D and **19,073,486,328,125** in 8D. Running one constructed seed avoids that enumeration.

The mathematical model has no fixed dimension cap. The Rust implementation uses `u64` glyph IDs: $5^{27}$ fits at $D=12$, but $5^{29}$ exceeds the range at $D=13$. Shape products must also fit `usize`. These limits are separate from the CLI range and the three indexed dimensions.

The [binary index](src/query.rs) starts with `ALXIDX03` and a 64-bit record count. Each record costs 60 fixed bytes plus eight bytes per packed 64-bit word. The snapshot occupies 607,895,716 bytes.

## VII. Independent derivation and related work

Alexandria was developed independently from first principles, beginning with the constraint that no transition may overwrite an existing glyph. The parallels with the literature below were identified only after the model and the square-number construction were in place. These works are cited for comparison, not as sources of the design.

- **Insertion.** Kaoru Fujioka's [*A Two-Dimensional Extension of Insertion Systems*](https://doi.org/10.1007/978-3-319-13749-0_16) (2014) studies picture languages generated by row and column insertions, including insertions aligned across a picture. Here the object of study is the temporal trace of a single reader whose next location depends on the changed shape.
- **Square-number signals.** Naoki Kamikawa and Hiroshi Umeo's [*A Study on Sequence Generation Powers of Small Cellular Automata*](https://doi.org/10.9746/jcmsi.5.191) (2012, Theorem 8) gives a three-state cellular automaton generating squares in real time. The Scroll result is specific to this reader and insertion rule, not a limitation of one-dimensional automata in general.
- **Reversal.** Charles Bennett's [*Logical Reversibility of Computation*](https://doi.org/10.1147/rd.176.0525) (1973) established the role of retained history in reversible computation. Alexandria recovers a seed from the resulting volume and an ordered splice log. It does not claim that the volume alone uniquely determines its predecessor.

## Conclusion

The Scroll preserves every glyph, yet the portion of its past that can affect the future remains bounded for each finite seed. The Folio changes the relation between memory and address. At tick 5 it reads a cell that did not exist at tick 4, in a row it had already crossed. Repeated indefinitely, that displacement produces the squares. A fixed 3D Codex seed likewise sustains insertions on all three axes and grows its logical volume cubically.

These results establish stream and volume-growth behavior under a specified scanning convention. They establish neither randomness nor universal computation. Which other schedules can arise from finite seeds, and which survive a change in the scanning convention, remain open here.

## Acknowledgements

The proofs use Lean's core list and arithmetic libraries. The simulation uses the Rust standard library; the catalog export and replay tools use `serde` and `serde_json`.
