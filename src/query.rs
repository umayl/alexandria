use crate::hyper::{Book, ReadEvent};
use serde::Deserialize;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

/// Parity of final glyphs (1D) or axis spans (higher dimensions).
/// Runs that exhaust the tick budget are truncated at `--horizon`.
#[derive(Debug, Clone)]
pub struct FlatBookEntry {
    pub dimension: u8,
    pub regime: u8,
    pub halted: u8,
    pub seed_len: u8,
    pub seed_n: u16,
    pub k_star: u16,
    pub dirs: u16,
    pub nested_dirs: u16,
    pub dim_d_x1000: u16,
    pub kappa_f_x1000: i16,
    pub final_cells: u32,
    pub ticks: u32,
    pub bit_len: u16,             // Exact number of recorded valence bits
    pub behavior_words: Vec<u64>, // Variable-length bit-packed trajectory (64 bits per word)
    pub seed_prefix: [u64; 4],
}

impl FlatBookEntry {
    /// The index stores at most four glyphs, even for a larger seed.
    pub fn inline_seed(&self) -> Option<&[u64]> {
        self.seed_prefix.get(..self.seed_len as usize)
    }

    pub fn observation(&self) -> Observation {
        if self.dimension == 1 {
            Observation::TerminalGlyphParity
        } else {
            Observation::AxisSpanParity
        }
    }

    pub fn span_bits<const D: usize>(book: &Book<D>, limit: usize) -> (u16, Vec<u64>) {
        let bits: Vec<_> = book.axis_spans.iter().flatten()
            .take(limit.min(u16::MAX as usize))
            .map(|span| (span.fill_id % 5) as u8 & 1)
            .collect();
        Self::pack_bits_var(&bits)
    }

    /// Check the whole recorded observation, not just the requested window.
    pub fn verify_seed(&self, seed: &[u64]) -> Result<(), &'static str> {
        let n = self.seed_n as usize;
        if !(1..=3).contains(&self.dimension) || n == 0
            || n.checked_pow(self.dimension.into()) != Some(seed.len())
            || seed.len().min(255) != self.seed_len as usize
            || !seed.starts_with(&self.seed_prefix[..seed.len().min(4)])
        {
            return Err("seed does not match the catalog shape and prefix");
        }
        let limit = self.bit_len as usize;
        let ticks = self.ticks as usize;
        let (end, cells, (len, words)) = match self.dimension {
            1 => {
                if seed.iter().any(|&g| g >= crate::RULE_SPACE as u64) {
                    return Err("invalid Scroll glyph");
                }
                let mut scroll = crate::Scroll::from_glyphs(seed.iter().map(|&g| g as u16).collect());
                let end = scroll.run(ticks);
                let bits: Vec<_> = scroll.glyphs.iter().take(limit)
                    .map(|&g| crate::Glyph1D::decode(g).v & 1).collect();
                (end, scroll.glyphs.len(), Self::pack_bits_var(&bits))
            }
            2 => self.replay_cube::<2>(seed),
            3 => self.replay_cube::<3>(seed),
            _ => unreachable!(),
        };
        if end != (ticks, self.halted == 1) || cells.min(u32::MAX as usize) != self.final_cells as usize
            || len != self.bit_len || words != self.behavior_words
        {
            return Err("replay differs from the catalog record");
        }
        Ok(())
    }

    fn replay_cube<const D: usize>(&self, seed: &[u64]) -> ((usize, bool), usize, (u16, Vec<u64>)) {
        let mut book = Book::<D>::from_nd_cube(self.seed_n as usize, seed.to_vec());
        let end = book.run(self.ticks as usize);
        (end, book.total_cells(), Self::span_bits(&book, self.bit_len as usize))
    }

    pub fn regime_code(regime: &str) -> u8 {
        match regime {
            "Inert" => 0,
            "Self-Halting" => 1,
            "Homogeneous-Quine" => 2,
            _ => 3,
        }
    }

    pub fn regime_name(&self) -> &'static str {
        match self.regime {
            0 => "Inert",
            1 => "Self-Halting",
            2 => "Homogeneous-Quine",
            _ => "Heterogeneous-Expander",
        }
    }

    #[inline(always)]
    pub fn dim_d(&self) -> f64 {
        self.dim_d_x1000 as f64 / 1000.0
    }

    #[inline(always)]
    pub fn kappa_f(&self) -> f64 {
        self.kappa_f_x1000 as f64 / 1000.0
    }

    /// Packs any slice of binary valence outputs (`v & 1`) into a variable-length `Vec<u64>`.
    #[inline]
    pub fn pack_bits_var(bits: &[u8]) -> (u16, Vec<u64>) {
        let len = bits.len().min(u16::MAX as usize);
        let words_len = (len + 63) / 64;
        let mut words = vec![0u64; words_len];
        for (i, &b) in bits.iter().take(len).enumerate() {
            if (b & 1) != 0 {
                words[i >> 6] |= 1u64 << (i & 63);
            }
        }
        (len as u16, words)
    }

    fn write_to<W: Write>(&self, w: &mut W) -> std::io::Result<()> {
        w.write_all(&[self.dimension, self.regime, self.halted, self.seed_len])?;
        w.write_all(&self.seed_n.to_le_bytes())?;
        w.write_all(&self.k_star.to_le_bytes())?;
        w.write_all(&self.dirs.to_le_bytes())?;
        w.write_all(&self.nested_dirs.to_le_bytes())?;
        w.write_all(&self.dim_d_x1000.to_le_bytes())?;
        w.write_all(&self.kappa_f_x1000.to_le_bytes())?;
        w.write_all(&self.final_cells.to_le_bytes())?;
        w.write_all(&self.ticks.to_le_bytes())?;
        w.write_all(&self.bit_len.to_le_bytes())?;
        w.write_all(&(self.behavior_words.len() as u16).to_le_bytes())?;
        for &word in &self.behavior_words {
            w.write_all(&word.to_le_bytes())?;
        }
        for &g in &self.seed_prefix {
            w.write_all(&g.to_le_bytes())?;
        }
        Ok(())
    }

    fn read_from<R: Read>(r: &mut R) -> std::io::Result<Self> {
        let mut head = [0u8; 4];
        r.read_exact(&mut head)?;
        let mut b2 = [0u8; 2];
        let mut b4 = [0u8; 4];
        let mut b8 = [0u8; 8];

        r.read_exact(&mut b2)?; let seed_n = u16::from_le_bytes(b2);
        r.read_exact(&mut b2)?; let k_star = u16::from_le_bytes(b2);
        r.read_exact(&mut b2)?; let dirs = u16::from_le_bytes(b2);
        r.read_exact(&mut b2)?; let nested_dirs = u16::from_le_bytes(b2);
        r.read_exact(&mut b2)?; let dim_d_x1000 = u16::from_le_bytes(b2);
        r.read_exact(&mut b2)?; let kappa_f_x1000 = i16::from_le_bytes(b2);
        r.read_exact(&mut b4)?; let final_cells = u32::from_le_bytes(b4);
        r.read_exact(&mut b4)?; let ticks = u32::from_le_bytes(b4);
        r.read_exact(&mut b2)?; let bit_len = u16::from_le_bytes(b2);
        r.read_exact(&mut b2)?; let w_count = u16::from_le_bytes(b2) as usize;

        let mut behavior_words = Vec::with_capacity(w_count);
        for _ in 0..w_count {
            r.read_exact(&mut b8)?;
            behavior_words.push(u64::from_le_bytes(b8));
        }
        let mut seed_prefix = [0u64; 4];
        for slot in &mut seed_prefix {
            r.read_exact(&mut b8)?;
            *slot = u64::from_le_bytes(b8);
        }

        Ok(Self {
            dimension: head[0],
            regime: head[1],
            halted: head[2],
            seed_len: head[3],
            seed_n,
            k_star,
            dirs,
            nested_dirs,
            dim_d_x1000,
            kappa_f_x1000,
            final_cells,
            ticks,
            bit_len,
            behavior_words,
            seed_prefix,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observation {
    TerminalGlyphParity,
    AxisSpanParity,
}

#[derive(Debug)]
pub struct CatalogMatch<'a> {
    pub entry: &'a FlatBookEntry,
    pub bit_offset: usize,
    pub observation: Observation,
    /// Ordinal in this dimension's `top_books`, in the original index order.
    pub wing_index: Option<usize>,
}

/// Only deserialize the seed columns of the companion hyper_wings.json export.
#[derive(Deserialize)]
pub struct WingSeeds {
    wing_2d: Wing,
    wing_3d: Wing,
}

#[derive(Deserialize)]
struct Wing {
    top_books: Vec<ExportedBook>,
}

#[derive(Deserialize)]
struct ExportedBook {
    seed_cells: Vec<u64>,
}

impl WingSeeds {
    pub fn load(path: impl AsRef<Path>) -> std::io::Result<Self> {
        Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?)
    }

    /// Full cube seeds in export order. The binary index alone only has prefixes.
    pub fn cubes<const D: usize>(&self, side: usize) -> impl Iterator<Item = &[u64]> {
        let wing = match D {
            2 => &self.wing_2d,
            3 => &self.wing_3d,
            _ => panic!("hyper_wings.json contains only 2D and 3D seeds"),
        };
        let cells = side.checked_pow(D as u32).expect("cube size overflow");
        wing.top_books.iter().map(|book| book.seed_cells.as_slice())
            .filter(move |seed| seed.len() == cells)
    }
}

/// Run each seed independently and return its first matching contiguous reader window.
/// The predicate sees actual events, not parity bits, and cannot steer the reader.
pub fn search_traces<const D: usize, S: AsRef<[u64]>>(
    shape: [usize; D],
    seeds: impl IntoIterator<Item = S>,
    max_ticks: usize,
    window: usize,
    mut accepts: impl FnMut(&[ReadEvent<D>]) -> bool,
) -> impl Iterator<Item = (S, Vec<ReadEvent<D>>)> {
    assert!(window > 0, "a trace window must contain at least one read");
    let mut events = Vec::new();
    seeds.into_iter().filter_map(move |seed| {
        events.clear();
        let mut book = Book::new(shape, seed.as_ref().to_vec());
        book.run_traced(max_ticks, |event| events.push(event));
        let witness = events.windows(window).find(|slice| accepts(slice))?;
        Some((seed, witness.to_vec()))
    })
}

impl CatalogMatch<'_> {
    /// A matched bit window alone is not a generator. Return only a replayed seed.
    pub fn replay<'a>(&'a self, wings: Option<&'a WingSeeds>) -> Result<&'a [u64], &'static str> {
        let seed = if let Some(seed) = self.entry.inline_seed() {
            seed
        } else {
            let i = self.wing_index.ok_or("only a seed prefix is available")?;
            let wings = wings.ok_or("full seed requires the matching hyper_wings.json")?;
            let wing = match self.entry.dimension {
                2 => &wings.wing_2d,
                3 => &wings.wing_3d,
                _ => return Err("unsupported wing dimension"),
            };
            &wing.top_books.get(i).ok_or("missing wing record")?.seed_cells
        };
        self.entry.verify_seed(seed)?;
        Ok(seed)
    }
}

#[derive(Debug, Default, Clone)]
pub struct LibraryIndex {
    pub entries: Vec<FlatBookEntry>,
}

#[derive(Debug, Default, Clone)]
pub struct BookQuery {
    pub dimension: Option<u8>,
    pub regime: Option<u8>,
    pub halted: Option<bool>,
    pub min_dirs: u16,
    pub min_nested: u16,
    pub min_k_star: u16,
    pub min_dim_d: f64,
    pub max_kappa_f: Option<f64>,
}

impl BookQuery {
    pub fn new() -> Self { Self::default() }
    pub fn dimension(mut self, d: u8) -> Self { self.dimension = Some(d); self }
    pub fn regime(mut self, r: &str) -> Self { self.regime = Some(FlatBookEntry::regime_code(r)); self }
    pub fn halted(mut self, h: bool) -> Self { self.halted = Some(h); self }
    pub fn min_dirs(mut self, n: u16) -> Self { self.min_dirs = n; self }
    pub fn min_nested(mut self, n: u16) -> Self { self.min_nested = n; self }
    pub fn min_k_star(mut self, k: u16) -> Self { self.min_k_star = k; self }
    pub fn min_dim_d(mut self, d: f64) -> Self { self.min_dim_d = d; self }
    pub fn max_kappa_f(mut self, kf: f64) -> Self { self.max_kappa_f = Some(kf); self }
}

impl LibraryIndex {
    pub fn new() -> Self { Self { entries: Vec::new() } }
    pub fn push(&mut self, entry: FlatBookEntry) { self.entries.push(entry); }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let file = File::create(path)?;
        let mut w = BufWriter::new(file);
        w.write_all(b"ALXIDX03")?;
        w.write_all(&(self.entries.len() as u64).to_le_bytes())?;
        for e in &self.entries {
            e.write_to(&mut w)?;
        }
        w.flush()
    }

    pub fn load<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let mut r = BufReader::new(file);
        let mut magic = [0u8; 8];
        r.read_exact(&mut magic)?;
        assert_eq!(&magic, b"ALXIDX03", "Invalid Alexandria v3 index header");
        let mut count_buf = [0u8; 8];
        r.read_exact(&mut count_buf)?;
        let count = u64::from_le_bytes(count_buf) as usize;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            entries.push(FlatBookEntry::read_from(&mut r)?);
        }
        Ok(Self { entries })
    }

    #[inline(always)]
    fn extract_window_u64(words: &[u64], shift: usize) -> u64 {
        let w = shift >> 6;
        if w >= words.len() { return 0; }
        let b = shift & 63;
        if b == 0 {
            words[w]
        } else if w + 1 < words.len() {
            (words[w] >> b) | (words[w + 1] << (64 - b))
        } else {
            words[w] >> b
        }
    }

    fn matches_at_offsets(&self, bits: &[u8], prefix: bool) -> impl Iterator<Item = CatalogMatch<'_>> {
        let len = bits.len();
        let (_, words) = FlatBookEntry::pack_bits_var(bits);
        let tail = len % 64;
        let mask = if tail == 0 { u64::MAX } else { (1u64 << tail) - 1 };
        let mut ordinals = [0usize; 2];
        self.entries.iter().filter_map(move |entry| {
            let wing_index = match entry.dimension {
                2 | 3 => {
                    let next = &mut ordinals[entry.dimension as usize - 2];
                    *next += 1;
                    Some(*next - 1)
                }
                _ => None,
            };
            let last = (entry.bit_len as usize).checked_sub(len)?;
            let bit_offset = (0..=if prefix { 0 } else { last }).find(|&offset| {
                words.iter().enumerate().all(|(i, &word)| {
                    let actual = Self::extract_window_u64(&entry.behavior_words, offset + i * 64);
                    let diff = actual ^ word;
                    if i + 1 == words.len() { diff & mask == 0 } else { diff == 0 }
                })
            })?;
            Some(CatalogMatch { entry, bit_offset, observation: entry.observation(), wing_index })
        })
    }

    /// First exact contiguous occurrence per matching entry, in catalog order.
    pub fn bit_matches(&self, bits: &[u8]) -> impl Iterator<Item = CatalogMatch<'_>> {
        self.matches_at_offsets(bits, false)
    }

    pub fn match_prefix_bits(&self, bits: &[u8]) -> Option<&FlatBookEntry> {
        self.matches_at_offsets(bits, true).next().map(|hit| hit.entry)
    }

    pub fn match_subsequence_bits(&self, bits: &[u8]) -> Option<&FlatBookEntry> {
        self.bit_matches(bits).next().map(|hit| hit.entry)
    }

    pub fn query<'a>(&'a self, q: &'a BookQuery) -> Vec<&'a FlatBookEntry> {
        self.entries.iter().filter(|e| {
            if let Some(d) = q.dimension { if e.dimension != d { return false; } }
            if let Some(r) = q.regime { if e.regime != r { return false; } }
            if let Some(h) = q.halted { if (e.halted == 1) != h { return false; } }
            if e.dirs < q.min_dirs || e.nested_dirs < q.min_nested || e.k_star < q.min_k_star { return false; }
            if e.dim_d() < q.min_dim_d { return false; }
            if let Some(max_kf) = q.max_kappa_f { if e.kappa_f() > max_kf { return false; } }
            true
        }).collect()
    }

    pub fn nearest_topology(
        &self,
        target_dirs: f64,
        target_nested: f64,
        target_k: f64,
        target_d: f64,
        target_kf: f64,
        require_nested: bool,
    ) -> Option<(&FlatBookEntry, f64)> {
        let mut best: Option<(&FlatBookEntry, f64)> = None;
        for e in &self.entries {
            if require_nested && e.nested_dirs == 0 { continue; }
            let dist_sq = ((e.dirs as f64 - target_dirs) / 50.0).powi(2)
                + ((e.nested_dirs as f64 - target_nested) / 40.0).powi(2)
                + ((e.k_star as f64 - target_k) / 2.5).powi(2)
                + ((e.dim_d() - target_d) / 0.8).powi(2)
                + ((e.kappa_f() - target_kf) / 2.0).powi(2);
            let d = dist_sq.sqrt();
            match best {
                None => best = Some((e, d)),
                Some((_, bd)) if d < bd => best = Some((e, d)),
                _ => {}
            }
        }
        best
    }
}
impl FlatBookEntry {
    /// Generative self-compression ratio: unfolded terminal cells divided by seed glyph count.
    #[inline]
    pub fn compression_ratio(&self) -> f64 {
        self.final_cells as f64 / (self.seed_len.max(1) as f64)
    }
}

impl LibraryIndex {
    /// Counts nested records, recorded expansion >= 2x, and both with at least two grammar rules.
    pub fn chaining_census(&self) -> (usize, usize, usize) {
        let mut with_scopes = 0usize;
        let mut compressors = 0usize;
        let mut full_chaining = 0usize;
        for e in &self.entries {
            let has_scope = e.nested_dirs >= 1;
            let is_comp = e.compression_ratio() >= 2.0;
            if has_scope { with_scopes += 1; }
            if is_comp { compressors += 1; }
            if has_scope && is_comp && e.k_star >= 2 {
                full_chaining += 1;
            }
        }
        (with_scopes, compressors, full_chaining)
    }

    pub fn find_compressed_generator(&self, target_bits: &[u8]) -> Option<(String, Vec<u64>)> {
        for hit in self.bit_matches(target_bits) {
            if let Ok(seed) = hit.replay(None) {
                return Some((
                    format!("Direct {}D Book (N={}, {:?} at bit {}, ticks={})",
                        hit.entry.dimension, hit.entry.seed_n, hit.observation, hit.bit_offset, hit.entry.ticks),
                    seed.to_vec(),
                ));
            }
        }

        // Four initial glyphs and at most one insertion per fallback tick.
        const UNPACK_TICKS: usize = 160;
        if target_bits.is_empty() || target_bits.len() > 4 + UNPACK_TICKS {
            return None;
        }
        let mut canonical_atoms: Vec<u16> = (0..crate::RULE_SPACE as u16)
            .map(|id| crate::hyper::HyperGlyph::<1>::decode(id as u64).canonical_id() as u16)
            .collect();
        canonical_atoms.sort_unstable();
        canonical_atoms.dedup();

        // All distinct self-chaining 2-glyph unpackers (nested_dirs >= 1 && k* >= 2)
        let mut unpackers: Vec<[u16; 2]> = self
            .entries
            .iter()
            .filter(|e| e.dimension == 1 && e.seed_len == 2 && e.nested_dirs >= 1 && e.k_star >= 2)
            .map(|e| [e.seed_prefix[0] as u16, e.seed_prefix[1] as u16])
            .collect();
        unpackers.sort_unstable();
        unpackers.dedup();

        let num_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let chunk_sz = (unpackers.len() + num_threads - 1) / num_threads;
        let atoms_ref = &canonical_atoms;

        std::thread::scope(|s| {
            let mut handles = Vec::new();
            for chunk in unpackers.chunks(chunk_sz.max(1)) {
                handles.push(s.spawn(move || {
                    for &[u0, u1] in chunk {
                        for &s0 in atoms_ref {
                            for &s1 in atoms_ref {
                                let mut scroll = crate::Scroll::from_glyphs(vec![u0, u1, s0, s1]);
                                let (ticks, _) = scroll.run(UNPACK_TICKS);
                                if scroll.glyphs.len() < target_bits.len() {
                                    continue;
                                }
                                let out_bits: Vec<u8> = scroll
                                    .glyphs
                                    .iter()
                                    .map(|&v| crate::Glyph1D::decode(v).v & 1)
                                    .collect();
                                if let Some(offset) = out_bits.windows(target_bits.len()).position(|w| w == target_bits) {
                                    return Some((
                                        format!("Compressed [Unpacker || Canonical_Seed] (TerminalGlyphParity at bit {offset}, ticks={ticks})"),
                                        vec![u0 as u64, u1 as u64, s0 as u64, s1 as u64],
                                    ));
                                }
                            }
                        }
                    }
                    None
                }));
            }
            handles.into_iter().find_map(|h| h.join().unwrap())
        })
    }

    pub fn native_self_query(&self, query_book: &[u16]) -> (usize, usize) {
        let candidates: Vec<&FlatBookEntry> = self
            .entries
            .iter()
            .filter(|e| e.dimension == 1 && e.halted == 1)
            .collect();
        let num_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let chunk_sz = (candidates.len() + num_threads - 1) / num_threads;

        std::thread::scope(|s| {
            let mut handles = Vec::new();
            for chunk in candidates.chunks(chunk_sz.max(1)) {
                handles.push(s.spawn(move || {
                    let mut m = 0usize;
                    let mut r = 0usize;
                    for e in chunk {
                        let slen = (e.seed_len as usize).min(4);
                        let mut combined = Vec::with_capacity(query_book.len() + slen);
                        combined.extend_from_slice(query_book);
                        for &g in &e.seed_prefix[..slen] {
                            combined.push(g as u16);
                        }
                        let base_len = combined.len();
                        let mut scroll = crate::Scroll::from_glyphs(combined);
                        let (ticks, halted) = scroll.run(base_len * 2);
                        if halted && ticks == base_len && scroll.glyphs.len() == base_len {
                            m += 1;
                        } else {
                            r += 1;
                        }
                    }
                    (m, r)
                }));
            }
            let mut total_m = 0usize;
            let mut total_r = 0usize;
            for h in handles {
                let (m, r) = h.join().unwrap();
                total_m += m;
                total_r += r;
            }
            (total_m, total_r)
        })
    }

    pub fn compose_pipeline(&self, books: &[&[u16]], max_ticks: usize) -> (Vec<u16>, bool, bool) {
        let seed: Vec<u16> = books.iter().flat_map(|b| b.iter().copied()).collect();
        let initial = crate::Scroll::from_glyphs(seed);
        let mut scroll = initial.clone();
        let (_, halted) = scroll.run(max_ticks);
        let terminal = scroll.glyphs.clone();
        scroll.reverse_all();
        let reversible = scroll == initial;
        (terminal, halted, reversible)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(bits: &[u8]) -> FlatBookEntry {
        let (bit_len, behavior_words) = FlatBookEntry::pack_bits_var(bits);
        FlatBookEntry {
            dimension: 1, regime: 0, halted: 1, seed_len: 1, seed_n: 1,
            k_star: 0, dirs: 0, nested_dirs: 0, dim_d_x1000: 0, kappa_f_x1000: 0,
            final_cells: 1, ticks: 1, bit_len, behavior_words, seed_prefix: [0; 4],
        }
    }

    #[test]
    fn exact_across_unaligned_words_and_record_end() {
        let mut pattern = vec![0; 131];
        pattern[0] = 1;
        pattern[130] = 1;
        let mut index = LibraryIndex::new();
        index.push(entry(&pattern[..64]));
        let mut wrong = pattern.clone();
        wrong[130] = 0;
        index.push(entry(&wrong));
        let mut shifted = vec![0; 63];
        shifted.extend_from_slice(&pattern);
        shifted.push(1);
        index.push(entry(&shifted));
        assert!(index.match_prefix_bits(&pattern).is_none());
        let hit = index.bit_matches(&pattern).next().unwrap();
        assert_eq!(hit.bit_offset, 63);
        assert_eq!(hit.observation, Observation::TerminalGlyphParity);
        assert!(index.match_subsequence_bits(&[pattern.clone(), vec![0]].concat()).is_none());
        index.push(entry(&pattern));
        assert!(index.match_prefix_bits(&pattern).is_some());
        assert!(index.match_prefix_bits(&vec![0; 65536]).is_none());
        assert!(index.match_prefix_bits(&[]).is_some());
    }

    #[test]
    fn truncated_hit_needs_the_correct_wing_and_does_not_shadow_a_generator() {
        let mut index = LibraryIndex::new();
        index.push(FlatBookEntry { dimension: 2, ..entry(&[1]) });
        index.push(FlatBookEntry {
            dimension: 2, seed_n: 3, seed_len: 9, final_cells: 9, ticks: 9,
            ..entry(&[0, 0])
        });
        index.push(entry(&[0]));
        let hit = index.bit_matches(&[0]).next().unwrap();
        assert_eq!(hit.observation, Observation::AxisSpanParity);
        assert_eq!(hit.wing_index, Some(1));
        assert!(hit.replay(None).is_err());
        let mut wings: WingSeeds = serde_json::from_str(r#"{
            "wing_2d":{"top_books":[{"seed_cells":[1]},{"seed_cells":[0,0,0,0,0,0,0,0,0]}]},
            "wing_3d":{"top_books":[]}
        }"#).unwrap();
        assert_eq!(hit.replay(Some(&wings)).unwrap(), &[0; 9]);
        wings.wing_2d.top_books[1].seed_cells[8] = 1;
        assert!(hit.replay(Some(&wings)).is_err());
        assert_eq!(index.find_compressed_generator(&[0]).unwrap().1, [0]);
    }

    #[test]
    fn search_follows_a_copy_across_a_wrap() {
        let seeds = [1090, 1085].map(|glyph| {
            let mut seed = [34; 16];
            seed[11] = glyph;
            seed[12] = 9686;
            seed
        });
        let hits: Vec<_> = search_traces([4, 4], seeds, 14, 3, |w| {
            let Some(write) = w[1].splice else { return false };
            w[0].splice.is_none() && w[0].glyph == w[1].last_pass
                && write.axis == 1 && write.fill_id == w[0].glyph
                && w[2].coords[1] == write.insert_idx && w[2].glyph == write.fill_id
                && w[2].splice.is_some_and(|s| s.axis == 0)
        }).collect();
        assert_eq!(hits.len(), 1);
        let (seed, witness) = &hits[0];
        assert_eq!(seed[11], 1085);
        assert_eq!(witness[0].tick, 11);
        assert_eq!(witness[1].shape, [4, 4]);
        assert_eq!(witness[2].shape, [4, 5]);
        assert_eq!(witness[2].coords, [2, 3]);
        assert_eq!(witness[2].last_fail, 9686);
    }

    #[test]
    #[ignore = "requires the generated index and matching wing export"]
    fn replay_local_catalog() {
        let index = LibraryIndex::load(Path::new("results").join("alexandria.idx")).unwrap();
        let wings = WingSeeds::load(Path::new("results").join("hyper_wings.json")).unwrap();
        for dimension in 1..=3 {
            let hit = index.bit_matches(&[0, 1]).find(|hit| {
                hit.entry.dimension == dimension
                    && (hit.entry.inline_seed().is_some() == (dimension == 1))
            }).unwrap();
            let seed = hit.replay(Some(&wings)).unwrap();
            println!("{dimension}D: {} glyphs, {:?} offset {}", seed.len(), hit.observation, hit.bit_offset);
        }
        let (seed, events) = search_traces([2, 2], wings.cubes::<2>(2), 4, 2, |w| {
            w[0].splice.is_some_and(|s| {
                s.fill_id != w[0].glyph && w[1].glyph == s.fill_id
                    && w[1].coords[s.axis] == s.insert_idx
            })
        }).next().expect("a deposited glyph read on the next tick");
        println!("Folio {seed:?}: {events:?}");
    }
}
