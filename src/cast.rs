use crate::*;

#[derive(Clone)]
pub struct Cast {
    pub names: Vec<String>,
    pub ids: Vec<usize>,
    pub at: Map<String, usize>,
    pub raw: Map<String, usize>,
}

impl Default for Cast {
    fn default() -> Self {
        Self::new()
    }
}

impl Cast {
    pub fn new() -> Cast {
        Cast { at: Map::default(), raw: Map::default(), names: Vec::new(), ids: Vec::new() }
    }

    pub fn add(&mut self, names: &Names, raw: &str) -> usize {
        if let Some(i) = self.raw.get(raw).copied() {
            return i;
        }
        let name = names.canonical(raw);
        let i = self.at.get(&name).copied().unwrap_or(self.names.len());
        if i == self.names.len() {
            self.ids.push(names.id(&name));
            self.at.insert(name.clone(), i);
            self.names.push(name);
        }
        self.raw.insert(raw.to_string(), i);
        i
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.at.get(name).copied()
    }

    pub fn is(&self, who: usize, name: &str) -> bool {
        self.names[who] == name
    }

    pub fn same(&self, a: usize, b: usize) -> bool {
        if a == b {
            return !self.names[a].is_empty();
        }
        if self.ids[a] != 0 && self.ids[b] != 0 {
            return false;
        }
        let x = self.names[a].to_lowercase();
        let y = self.names[b].to_lowercase();
        if x.is_empty() || y.is_empty() {
            return false;
        }
        x.starts_with(&y) || y.starts_with(&x)
    }

    pub fn raw_same(&self, raw: &str, who: usize) -> bool {
        if let Some(i) = self.raw.get(raw).copied() {
            return self.same(i, who);
        }
        false
    }

    pub fn known(&self, raw: &str) -> Option<usize> {
        self.raw.get(raw).copied()
    }
}
