use std::hash::{BuildHasherDefault, Hasher};

pub type Map<K, V> = indexmap::IndexMap<K, V, BuildHasherDefault<Quick>>;
pub type Set<T> = indexmap::IndexSet<T, BuildHasherDefault<Quick>>;

#[derive(Default, Clone, Copy)]
pub struct Quick(u64);

impl Quick {
    fn mix(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut b = [0u8; 8];
            b[..c.len()].copy_from_slice(c);
            self.mix(u64::from_le_bytes(b));
        }
    }

    fn write_u8(&mut self, x: u8) {
        self.mix(x as u64);
    }

    fn write_u64(&mut self, x: u64) {
        self.mix(x);
    }

    fn write_usize(&mut self, x: usize) {
        self.mix(x as u64);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
}

pub struct NotALog {
    pub why: String,
}

pub enum Fault {
    Json,
    NotALog(String),
    File(String),
}

impl From<NotALog> for Fault {
    fn from(e: NotALog) -> Fault {
        Fault::NotALog(e.why)
    }
}

pub fn read_file(path: &str) -> Result<Vec<u8>, Fault> {
    std::fs::read(path).map_err(|_| Fault::File(path.to_string()))
}

pub fn find_from(s: &str, word: &str, from: usize) -> Option<usize> {
    s.get(from..)?.find(word).map(|i| i + from)
}

pub fn parse_count(s: &str) -> Option<usize> {
    if s.starts_with('+') { None } else { s.parse().ok() }
}

pub fn parse_number(s: &str) -> Option<f64> {
    s.parse().ok().filter(|x: &f64| x.is_finite())
}
