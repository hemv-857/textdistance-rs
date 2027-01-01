pub struct BZ2NCD;

impl Default for BZ2NCD {
    fn default() -> Self {
        Self
    }
}

impl BZ2NCD {
    pub fn new() -> Self {
        Self
    }

    fn compress_size(&self, data: &str) -> f64 {
        use std::io::Write;
        let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::new(9));
        encoder.write_all(data.as_bytes()).ok();
        let compressed = encoder.finish().unwrap_or_default();
        // Strip 15 bytes of header to match Python's codecs.encode(data, 'bz2_codec')[15:].
        // Python's slice is empty for a stream of 15 bytes or fewer, so the empty
        // input (a 14-byte stream) has size 0 rather than its full length.
        compressed.get(15..).map_or(0, |stripped| stripped.len()) as f64
    }

    fn ncd(&self, s1: &str, s2: &str) -> f64 {
        let c1 = self.compress_size(s1);
        let c2 = self.compress_size(s2);
        let concat_min = self
            .compress_size(&format!("{}{}", s1, s2))
            .min(self.compress_size(&format!("{}{}", s2, s1)));
        let min_compressed = c1.min(c2);
        let max_compressed = c1.max(c2);
        if max_compressed == 0.0 {
            return 0.0;
        }
        (concat_min - min_compressed) / max_compressed
    }

    pub fn distance(&self, s1: &str, s2: &str) -> f64 {
        self.ncd(s1, s2)
    }

    pub fn similarity(&self, s1: &str, s2: &str) -> f64 {
        1.0 - self.ncd(s1, s2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bz2_ncd_empty_inputs_match_python() {
        let alg = BZ2NCD::new();
        assert_eq!(alg.compress_size(""), 0.0);
        assert!((alg.distance("", "a") - 1.0).abs() < 1e-10);
        assert!((alg.distance("", "ab") - 1.0).abs() < 1e-10);
        assert!((alg.distance("", "") - 0.0).abs() < 1e-10);
        assert!((alg.distance("a", "") - 1.0).abs() < 1e-10);
        let non_empty = alg.distance("test", "nani");
        assert!(non_empty > 0.0 && non_empty < 1.0);
    }

    #[test]
    fn test_bz2_ncd() {
        let alg = BZ2NCD::new();
        let same = alg.distance("test", "test");
        let diff = alg.distance("test", "nani");
        assert!(same <= diff);
    }
}
