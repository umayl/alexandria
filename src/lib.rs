pub mod hyper;
pub mod inverse;
pub mod query;
pub mod universal;
pub mod universal_3d;

pub const RULE_SPACE: usize = 3125;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Glyph1D {
    pub v: u8,
    pub g: u8,
    pub a: u8,
    pub o: u8,
    pub omega: u8,
}

impl Glyph1D {
    #[inline(always)]
    pub fn decode(id: u16) -> Self {
        let mut x = id;
        let v = (x % 5) as u8;
        x /= 5;
        let g = (x % 5) as u8;
        x /= 5;
        let a = (x % 5) as u8;
        x /= 5;
        let o = (x % 5) as u8;
        x /= 5;
        let omega = (x % 5) as u8;
        Self { v, g, a, o, omega }
    }

    #[inline(always)]
    pub fn encode(&self) -> u16 {
        (self.omega as u16) * 625
            + (self.o as u16) * 125
            + (self.a as u16) * 25
            + (self.g as u16) * 5
            + (self.v as u16)
    }
}

#[inline(always)]
pub const fn eval_gate(g: u8, x: u8, y: u8) -> bool {
    match g {
        0 => x == y,
        1 => x >= y,
        2 => x != y,
        3 => ((x ^ y) & 1) == 0,
        _ => {
            let a = x + 1;
            let b = y + 1;
            (a == 2 && (b == 2 || b == 4))
                || (a == 3 && b == 3)
                || (a == 4 && (b == 2 || b == 4))
                || (a == 5 && b == 5)
        }
    }
}

#[inline(always)]
pub fn synthesize_glyph(curr_id: u16, back_id: u16, omega: u8) -> u16 {
    (curr_id + back_id + (omega as u16) + 1) % (RULE_SPACE as u16)
}

#[derive(Debug, Clone)]
pub struct GrammarStats {
    pub k_star: usize,
    pub l_star: usize,
    pub sophistication: f64,
}

pub struct GrammarAnalyzer;

impl GrammarAnalyzer {
    pub fn analyze_sequence(seq: &[u16]) -> GrammarStats {
        if seq.len() < 4 {
            return GrammarStats {
                k_star: 0,
                l_star: seq.len(),
                sophistication: 0.0,
            };
        }
        let mut current: Vec<u32> = seq.iter().map(|&x| x as u32).collect();
        let mut next_sym = RULE_SPACE as u32;
        let mut rules = 0usize;

        while current.len() >= 4 && rules < 128 {
            let mut best_pair = (0u32, 0u32);
            let mut best_count = 1usize;
            for i in 0..(current.len() - 1) {
                let pair = (current[i], current[i + 1]);
                let mut count = 1usize;
                let mut j = i + 2;
                while j + 1 < current.len() {
                    if (current[j], current[j + 1]) == pair {
                        count += 1;
                        j += 2;
                    } else {
                        j += 1;
                    }
                }
                if count > best_count {
                    best_count = count;
                    best_pair = pair;
                }
            }
            if best_count < 2 {
                break;
            }
            let mut compressed = Vec::with_capacity(current.len());
            let mut i = 0;
            while i < current.len() {
                if i + 1 < current.len() && (current[i], current[i + 1]) == best_pair {
                    compressed.push(next_sym);
                    i += 2;
                } else {
                    compressed.push(current[i]);
                    i += 1;
                }
            }
            current = compressed;
            next_sym += 1;
            rules += 1;
        }
        GrammarStats {
            k_star: rules,
            l_star: current.len(),
            sophistication: (rules as f64) * 2.0 + (current.len() as f64).ln_1p(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scroll {
    pub glyphs: Vec<u16>,
    pub reader: usize,
    pub ticks: usize,
    pub last_pass: u16,
    pub last_fail: u16,
    pub deltas: Vec<usize>,
    pub visit_counts: Vec<u32>,
}

impl Scroll {
    pub fn from_glyphs(glyphs: Vec<u16>) -> Self {
        let first = glyphs.first().copied().unwrap_or(0);
        let len = glyphs.len();
        Self {
            glyphs,
            reader: 0,
            ticks: 0,
            last_pass: first,
            last_fail: first,
            deltas: Vec::new(),
            visit_counts: vec![0; len],
        }
    }

    pub fn step(&mut self) -> bool {
        if self.reader >= self.glyphs.len() {
            return false;
        }
        if self.reader < self.visit_counts.len() {
            self.visit_counts[self.reader] += 1;
        }
        let curr_id = self.glyphs[self.reader];
        let g1 = Glyph1D::decode(curr_id);
        let back_idx = self.reader.saturating_sub(1);
        let back_id = self.glyphs[back_idx];
        let back_v = Glyph1D::decode(back_id).v;

        if eval_gate(g1.g, g1.v, back_v) {
            self.last_pass = curr_id;
        } else {
            let synth_id = match g1.a {
                0 => back_id,
                1 => self.last_fail,
                2 => self.last_pass,
                3 => curr_id,
                _ => synthesize_glyph(curr_id, back_id, g1.omega),
            };
            self.last_fail = curr_id;
            let insert_at = (self.reader + g1.o as usize).min(self.glyphs.len());
            self.glyphs.insert(insert_at, synth_id);
            self.visit_counts.insert(insert_at, 0);
            self.deltas.push(insert_at);
        }
        self.reader += 1;
        self.ticks += 1;
        true
    }

    pub fn run(&mut self, max_ticks: usize) -> (usize, bool) {
        let mut steps = 0;
        while steps < max_ticks && self.step() {
            steps += 1;
        }
        (steps, self.reader >= self.glyphs.len())
    }

    pub fn reverse_all(&mut self) {
        while let Some(idx) = self.deltas.pop() {
            self.glyphs.remove(idx);
            self.visit_counts.remove(idx);
        }
        self.reader = 0;
        self.ticks = 0;
        self.last_pass = self.glyphs.first().copied().unwrap_or(0);
        self.last_fail = self.last_pass;
        self.visit_counts.fill(0);
    }

    pub fn detect_directories(&self) -> Vec<(usize, usize)> {
        let n = self.glyphs.len();
        if n < 3 {
            return Vec::new();
        }
        let mut dirs = Vec::new();
        for i in 0..(n - 2) {
            let hub = self.glyphs[i];
            let mut j = i + 2;
            while j < n {
                if self.glyphs[j] == hub {
                    dirs.push((i, j));
                    break;
                }
                j += 1;
            }
        }
        dirs
    }

    pub fn topological_dimension(&self) -> f64 {
        let n = self.glyphs.len();
        if n < 4 {
            return 1.0;
        }
        let dirs = self.detect_directories();
        if dirs.is_empty() {
            return 1.0;
        }
        let avg_span = dirs.iter().map(|&(u, v)| (v - u) as f64).sum::<f64>() / (dirs.len() as f64);
        1.0 + (1.0 + avg_span.ln_1p() * 0.45).min(2.5)
    }

    pub fn mean_forman_curvature(&self) -> f64 {
        let n = self.glyphs.len();
        if n < 2 {
            return 0.0;
        }
        let dirs = self.detect_directories();
        let mut deg = vec![2i32; n];
        deg[0] = 1;
        deg[n - 1] = 1;
        for &(u, v) in &dirs {
            deg[u] += 1;
            deg[v] += 1;
        }
        let mut sum_k = 0.0;
        let mut edges = 0usize;
        for i in 0..(n - 1) {
            sum_k += (4 - deg[i] - deg[i + 1]) as f64;
            edges += 1;
        }
        for &(u, v) in &dirs {
            sum_k += (4 - deg[u] - deg[v]) as f64;
            edges += 1;
        }
        sum_k / (edges.max(1) as f64)
    }

    pub fn hotspot_ratio(&self) -> f64 {
        if self.visit_counts.is_empty() {
            return 1.0;
        }
        let max_v = *self.visit_counts.iter().max().unwrap_or(&1) as f64;
        let avg_v = (self.visit_counts.iter().map(|&c| c as f64).sum::<f64>() / (self.visit_counts.len() as f64)).max(0.1);
        (max_v / avg_v).max(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewind_restores_registers_and_visits_before_replay() {
        let initial = Scroll::from_glyphs(vec![0, 6, 36]);
        let mut scroll = initial.clone();
        assert_eq!(scroll.run(3), (3, false));
        assert_eq!(scroll.glyphs, [0, 6, 0, 36]);
        let interrupted = scroll.clone();
        scroll.reverse_all();
        assert_eq!(scroll, initial);
        scroll.run(3);
        assert_eq!(scroll, interrupted);
        assert_eq!(scroll.run(1), (1, true));
        scroll.reverse_all();
        assert_eq!(scroll, initial);
    }
}
