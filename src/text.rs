use crate::*;

pub fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
pub fn starts_word(s: &str, prefix: &str) -> bool {
    s.starts_with(prefix) && (s.len() == prefix.len() || !is_word(s.as_bytes()[prefix.len()]))
}
pub fn has_word(s: &str, word: &str) -> bool {
    let mut from = 0;
    while from + word.len() <= s.len() {
        let at = find_from(s, word, from).unwrap_or(s.len());
        if at == s.len() {
            return false;
        }
        let end = at + word.len();
        if (at == 0 || !is_word(s.as_bytes()[at - 1])) && (end == s.len() || !is_word(s.as_bytes()[end])) {
            return true;
        }
        from = at + 1;
    }
    false
}
pub fn has_tag(tags: &str, tag: &str) -> bool {
    if !tags.contains(tag) {
        return false;
    }
    for t in tags.split("|") {
        if t.trim() == tag {
            return true;
        }
    }
    false
}
pub fn has_exact_tag(tags: &str, tag: &str) -> bool {
    if !tags.contains(tag) {
        return false;
    }
    for t in tags.split("|") {
        if t == tag {
            return true;
        }
    }
    false
}
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}
#[derive(Clone)]
pub struct SpanName {
    pub modifier: String,
    pub prefix: String,
    pub caster: String,
}

pub fn last_brackets(s: &str) -> Option<(usize, String)> {
    let t = s.trim_end();
    if !t.ends_with(")") {
        return None;
    }
    let open = t.rfind("(").unwrap_or(t.len());
    if open == t.len() || open + 2 >= t.len() {
        return None;
    }
    let inner = t[open + 1..t.len() - 1].to_string();
    if inner.contains(")") {
        return None;
    }
    Some((open, inner.clone()))
}
impl SpanName {
    pub fn of(buff: &str) -> SpanName {
        let mut n = SpanName { modifier: buff.trim().to_string(), prefix: String::new(), caster: String::new() };
        if let Some(b) = last_brackets(&n.modifier) {
            n.caster = b.1.clone();
            n.modifier = n.modifier[0..b.0].trim().to_string();
        }
        let from: usize = if n.modifier.starts_with("Suit_Ability_") {
            13
        } else if n.modifier.starts_with("Weapon_Ability_") {
            15
        } else {
            0
        };
        if from == 0 {
            return n;
        }
        let mut i = from;
        while i < n.modifier.len() && n.modifier.as_bytes()[i].is_ascii_digit() {
            i += 1;
        }
        let code = n.modifier[from..i].to_string();
        if code.is_empty() {
            return n;
        }
        if i < n.modifier.len() && n.modifier.as_bytes()[i] == b'_' {
            let mut j = i + 1;
            while j < n.modifier.len() && n.modifier.as_bytes()[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 {
                i = j;
            }
        }
        if i >= n.modifier.len() || !n.modifier.as_bytes()[i].is_ascii_whitespace() {
            return n;
        }
        let rest = n.modifier[i..n.modifier.len()].trim();
        if rest.is_empty() {
            return n;
        }
        n.prefix = code;
        n.modifier = rest.to_string();
        n
    }
}
