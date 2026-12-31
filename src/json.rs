use crate::Fault;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Null,
    False,
    True,
    Number,
    Text,
    Array,
    Object,
}

struct Part {
    kind: Kind,
    escaped: bool,
    start: u32,
    end: u32,
    next: u32,
    len: u32,
}

pub struct Doc {
    text: Vec<u8>,
    parts: Vec<Part>,
}

#[derive(Clone, Copy)]
pub struct Node<'a> {
    doc: &'a Doc,
    at: u32,
}

const DEEPEST: usize = 200;

struct Parser<'a> {
    text: &'a [u8],
    i: usize,
    parts: Vec<Part>,
}

impl Parser<'_> {
    fn skip(&mut self) {
        while matches!(self.text.get(self.i), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.i += 1;
        }
    }

    fn put(&mut self, kind: Kind, start: usize) -> usize {
        self.parts.push(Part { kind, escaped: false, start: start as u32, end: self.i as u32, next: self.parts.len() as u32 + 1, len: 0 });
        self.parts.len() - 1
    }

    fn word(&mut self, word: &str, kind: Kind) -> Option<()> {
        if !self.text[self.i..].starts_with(word.as_bytes()) {
            return None;
        }
        let start = self.i;
        self.i += word.len();
        self.put(kind, start);
        Some(())
    }

    fn string(&mut self) -> Option<()> {
        self.i += 1;
        let start = self.i;
        let mut escaped = false;
        loop {
            match *self.text.get(self.i)? {
                b'"' => break,
                b'\\' => {
                    escaped = true;
                    self.i += 2;
                }
                0..=31 => return None,
                _ => self.i += 1,
            }
        }
        let n = self.put(Kind::Text, start);
        self.parts[n].escaped = escaped;
        self.i += 1;
        Some(())
    }

    fn number(&mut self) -> Option<()> {
        let start = self.i;
        while matches!(self.text.get(self.i), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) {
            self.i += 1;
        }
        std::str::from_utf8(&self.text[start..self.i]).ok()?.parse::<f64>().ok()?;
        self.put(Kind::Number, start);
        Some(())
    }

    fn value(&mut self, depth: usize) -> Option<()> {
        self.skip();
        match *self.text.get(self.i)? {
            b'"' => self.string(),
            b'[' => self.list(Kind::Array, b']', depth),
            b'{' => self.list(Kind::Object, b'}', depth),
            b'n' => self.word("null", Kind::Null),
            b't' => self.word("true", Kind::True),
            b'f' => self.word("false", Kind::False),
            _ => self.number(),
        }
    }

    fn list(&mut self, kind: Kind, close: u8, depth: usize) -> Option<()> {
        if depth > DEEPEST {
            return None;
        }
        let n = self.put(kind, self.i);
        self.i += 1;
        let mut len = 0;
        self.skip();
        if self.text.get(self.i) == Some(&close) {
            self.i += 1;
        } else {
            loop {
                if kind == Kind::Object {
                    self.skip();
                    if self.text.get(self.i) != Some(&b'"') {
                        return None;
                    }
                    self.string()?;
                    self.skip();
                    if self.text.get(self.i) != Some(&b':') {
                        return None;
                    }
                    self.i += 1;
                }
                self.value(depth + 1)?;
                len += 1;
                self.skip();
                let c = *self.text.get(self.i)?;
                self.i += 1;
                if c == close {
                    break;
                }
                if c != b',' {
                    return None;
                }
            }
        }
        self.parts[n].end = self.i as u32;
        self.parts[n].next = self.parts.len() as u32;
        self.parts[n].len = len;
        Some(())
    }
}

impl Doc {
    pub fn parse(text: &[u8]) -> Result<Doc, Fault> {
        if std::str::from_utf8(text).is_err() || text.len() > u32::MAX as usize {
            return Err(Fault::Json);
        }
        let mut p = Parser { text, i: 0, parts: Vec::with_capacity(text.len() / 6) };
        p.value(0).ok_or(Fault::Json)?;
        p.skip();
        if p.i != text.len() {
            return Err(Fault::Json);
        }
        Ok(Doc { parts: p.parts, text: text.to_vec() })
    }

    pub fn root(&self) -> Node<'_> {
        Node { doc: self, at: 0 }
    }

    fn slice(&self, at: u32) -> &str {
        let p = &self.parts[at as usize];
        std::str::from_utf8(&self.text[p.start as usize..p.end as usize]).unwrap_or("")
    }

    fn string(&self, at: u32) -> String {
        let raw = self.slice(at);
        if self.parts[at as usize].escaped { unescape(raw) } else { raw.to_string() }
    }
}

fn unescape(raw: &str) -> String {
    let mut units: Vec<u16> = Vec::new();
    let mut out = String::with_capacity(raw.len());
    let mut it = raw.chars();
    while let Some(c) = it.next() {
        let e = if c == '\\' { it.next().unwrap_or('\\') } else { c };
        if c == '\\' && e == 'u' {
            let hex: String = it.by_ref().take(4).collect();
            units.push(u16::from_str_radix(&hex, 16).unwrap_or(0xfffd));
            continue;
        }
        if !units.is_empty() {
            out.push_str(&String::from_utf16_lossy(&units));
            units.clear();
        }
        out.push(if c != '\\' {
            c
        } else {
            match e {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\u{8}',
                'f' => '\u{c}',
                _ => e,
            }
        });
    }
    out.push_str(&String::from_utf16_lossy(&units));
    out
}

pub struct Elems<'a> {
    doc: &'a Doc,
    at: u32,
    left: u32,
}

pub struct Fields<'a>(Elems<'a>);

pub struct Pair<'a> {
    key: Node<'a>,
    pub value: Node<'a>,
}

impl<'a> Iterator for Elems<'a> {
    type Item = Node<'a>;
    fn next(&mut self) -> Option<Node<'a>> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        let n = Node { doc: self.doc, at: self.at };
        self.at = self.doc.parts[self.at as usize].next;
        Some(n)
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = Pair<'a>;
    fn next(&mut self) -> Option<Pair<'a>> {
        let key = self.0.next()?;
        self.0.left += 1;
        let value = self.0.next()?;
        Some(Pair { key, value })
    }
}

impl<'a> Pair<'a> {
    pub fn key(&self) -> String {
        self.key.doc.string(self.key.at)
    }
}

impl<'a> Node<'a> {
    fn kind(self) -> Kind {
        self.doc.parts[self.at as usize].kind
    }

    pub fn is_array(self) -> bool {
        self.kind() == Kind::Array
    }

    pub fn is_object(self) -> bool {
        self.kind() == Kind::Object
    }

    pub fn is_null(self) -> bool {
        self.kind() == Kind::Null
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    pub fn len(self) -> usize {
        self.doc.parts[self.at as usize].len as usize
    }

    fn parse_num<T: std::str::FromStr>(self) -> Option<T> {
        (self.kind() == Kind::Number).then(|| self.doc.slice(self.at).parse().ok()).flatten()
    }

    pub fn as_f64(self) -> Option<f64> {
        self.parse_num()
    }

    pub fn as_usize(self) -> Option<usize> {
        self.parse_num()
    }

    pub fn as_bool(self) -> Option<bool> {
        match self.kind() {
            Kind::True => Some(true),
            Kind::False => Some(false),
            _ => None,
        }
    }

    pub fn as_str(self) -> Option<String> {
        if self.kind() == Kind::Text { Some(self.doc.string(self.at)) } else { None }
    }

    pub fn elems(self) -> Elems<'a> {
        Elems { doc: self.doc, at: self.at + 1, left: if self.is_array() { self.len() as u32 } else { 0 } }
    }

    pub fn fields(self) -> Fields<'a> {
        Fields(Elems { doc: self.doc, at: self.at + 1, left: if self.is_object() { self.len() as u32 } else { 0 } })
    }

    pub fn get(self, key: &str) -> Option<Node<'a>> {
        let mut found = None;
        for f in self.fields() {
            let raw = self.doc.slice(f.key.at);
            if raw == key || (self.doc.parts[f.key.at as usize].escaped && f.key() == key) {
                found = Some(f.value);
            }
        }
        found
    }

    pub fn at(self, i: usize) -> Option<Node<'a>> {
        self.elems().nth(i)
    }

    pub fn encode(self) -> String {
        let p = &self.doc.parts[self.at as usize];
        let quote = if p.kind == Kind::Text { 1 } else { 0 };
        String::from_utf8_lossy(&self.doc.text[p.start as usize - quote..p.end as usize + quote]).into_owned()
    }
}

pub fn encode<T: serde::Serialize>(x: &T) -> String {
    serde_json::to_string(x).unwrap_or_default()
}
