use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

/// Variable-horizon Book record: stores full unfolded trajectory for finite Books,
/// or up to user-configured `--horizon` bits for infinite expanders.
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

    #[inline]
    pub fn match_prefix_bits(&self, bits: &[u8]) -> Option<&FlatBookEntry> {
        let len = bits.len().min(64);
        if len == 0 { return self.entries.first(); }
        let (_, pat_words) = FlatBookEntry::pack_bits_var(bits);
        let target = pat_words.first().copied().unwrap_or(0);
        let mask = if len == 64 { u64::MAX } else { (1u64 << len) - 1 };
        self.entries.iter().find(|e| {
            (e.bit_len as usize) >= len && (((e.behavior_words.first().copied().unwrap_or(0)) ^ target) & mask) == 0
        })
    }

    /// Scans across every recorded bit in each Book's variable-length trajectory (`0..e.bit_len`).
    pub fn match_subsequence_bits(&self, bits: &[u8]) -> Option<&FlatBookEntry> {
        let len = bits.len().min(64);
        if len == 0 { return self.entries.first(); }
        let (_, pat_words) = FlatBookEntry::pack_bits_var(bits);
        let target = pat_words.first().copied().unwrap_or(0);
        let mask = if len == 64 { u64::MAX } else { (1u64 << len) - 1 };
        self.entries.iter().find(|e| {
            let blen = e.bit_len as usize;
            if blen < len { return false; }
            let max_shift = blen - len;
            for shift in 0..=max_shift {
                if ((Self::extract_window_u64(&e.behavior_words, shift) ^ target) & mask) == 0 {
                    return true;
                }
            }
            false
        })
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
    /// Census of Books across the entire index that exhibit nested scoping, generative compression,
    /// and full internal chaining (`nested_dirs >= 1 && k_star >= 2 && compression_ratio >= 2.0`).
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
        if let Some(e) = self.match_subsequence_bits(target_bits) {
            let slen = (e.seed_len as usize).min(4);
            return Some((
                format!("Direct {}D Book (N={})", e.dimension, e.seed_n),
                e.seed_prefix[..slen].to_vec(),
            ));
        }

        // Complete lossless 1D canonical atom basis (755 quotient atoms, zero arbitrary slicing)
        let mut canonical_atoms: Vec<u16> = (0..crate::RULE_SPACE as u16)
            .map(|id| crate::hyper::HyperGlyph::<1>::decode(id as u64))
            .map(|hg| {
                let mut g = hg.gates[0];
                let mask = crate::hyper::GATE_MASK_LUT[g as usize][hg.v as usize];
                if mask == 0b11111 {
                    return hg.v as u16;
                }
                for cand in 0..g {
                    if crate::hyper::GATE_MASK_LUT[cand as usize][hg.v as usize] == mask {
                        g = cand;
                        break;
                    }
                }
                let omega = if hg.a == 4 { hg.omega } else { 0 };
                crate::Glyph1D { v: hg.v, g, a: hg.a, o: hg.offsets[0], omega }.encode()
            })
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
                                scroll.run(160);
                                if scroll.glyphs.len() < target_bits.len() {
                                    continue;
                                }
                                let out_bits: Vec<u8> = scroll
                                    .glyphs
                                    .iter()
                                    .map(|&v| crate::Glyph1D::decode(v).v & 1)
                                    .collect();
                                if out_bits.windows(target_bits.len()).any(|w| w == target_bits) {
                                    return Some((
                                        "Compressed [Unpacker || Canonical_Seed] (T^-1=true)".to_string(),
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
        let mut scroll = crate::Scroll::from_glyphs(seed.clone());
        let (_, halted) = scroll.run(max_ticks);
        let terminal = scroll.glyphs.clone();
        scroll.reverse_all();
        let reversible = scroll.glyphs == seed;
        (terminal, halted, reversible)
    }
}
