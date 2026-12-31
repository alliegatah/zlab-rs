use crate::*;

#[derive(Clone, PartialEq)]
pub enum Cell {
    Null,
    Num(f64),
    Text(String),
}

#[derive(Clone)]
pub struct Table {
    pub at: Map<String, usize>,
    pub lists: Vec<Vec<Cell>>,
    pub rows: Vec<Vec<Cell>>,
}

impl Cell {
    pub fn from_json(node: Node<'_>) -> Cell {
        if let Some(n) = node.as_f64() {
            return Cell::Num(n);
        }
        if let Some(s) = node.as_str() {
            return Cell::Text(s.clone());
        }
        Cell::Null
    }
}

fn cells_of(node: Node<'_>) -> Vec<Cell> {
    let mut out = Vec::with_capacity(node.len());
    let it = node.elems();
    for x in it {
        out.push(Cell::from_json(x));
    }
    out
}
impl Table {
    fn from_list(node: Node<'_>) -> Table {
        let mut t = Table { at: Map::default(), lists: Vec::new(), rows: Vec::with_capacity(node.len()) };
        let it = node.elems();
        for row in it {
            let mut cells: Vec<Cell> = vec![Cell::Null; t.lists.len()];
            let each = row.fields();
            for f in each {
                let key = f.key();
                let i = t.at.get(&key).copied().unwrap_or(t.lists.len());
                if i == t.lists.len() {
                    t.at.insert(key, i);
                    t.lists.push(Vec::new());
                }
                while cells.len() <= i {
                    cells.push(Cell::Null);
                }
                cells[i] = Cell::from_json(f.value);
            }
            t.rows.push(cells);
        }
        t
    }

    pub fn from_json(node: Node<'_>) -> Option<Table> {
        if node.is_array() {
            return Some(Table::from_list(node));
        }
        let columns = node.get("columns")?;
        let rows = node.get("rows")?;
        if !columns.is_array() || !rows.is_array() {
            return None;
        }
        let mut t = Table { at: Map::default(), lists: Vec::new(), rows: Vec::with_capacity(rows.len()) };
        let values = node.get("values");
        let names = columns.elems();
        for c in names {
            let name = c.as_str().unwrap_or_default();
            let mut list: Vec<Cell> = Vec::new();
            if let Some(v) = values
                && let Some(entries) = v.get(&name)
            {
                list = cells_of(entries);
            }
            t.at.insert(name, t.lists.len());
            t.lists.push(list);
        }
        let each = rows.elems();
        for row in each {
            t.rows.push(cells_of(row));
        }
        Some(t)
    }

    pub fn cell(&self, row: usize, column: &str) -> Cell {
        let Some(i) = self.at.get(column).copied() else {
            return Cell::Null;
        };
        let raw = self.rows[row].get(i).cloned().unwrap_or(Cell::Null);
        if self.lists[i].is_empty() {
            return raw;
        }
        match &raw {
            Cell::Num(n) => {
                if *n >= 0.0 {
                    self.lists[i].get(*n as usize).cloned().unwrap_or(Cell::Null)
                } else {
                    Cell::Null
                }
            }
            _ => Cell::Null,
        }
    }

    pub fn num(&self, row: usize, column: &str) -> Option<f64> {
        match self.cell(row, column) {
            Cell::Null => None,
            Cell::Num(n) => Some(n),
            Cell::Text(s) => {
                let n = parse_number(s.trim()).unwrap_or(f64::NAN);
                if n.is_finite() { Some(n) } else { None }
            }
        }
    }

    pub fn text(&self, row: usize, column: &str) -> String {
        match self.cell(row, column) {
            Cell::Null => String::new(),
            Cell::Num(n) => plain(n),
            Cell::Text(s) => s.clone(),
        }
    }

    pub fn is_null(&self, row: usize, column: &str) -> bool {
        self.cell(row, column) == Cell::Null
    }
}

pub fn plain(n: f64) -> String {
    let s = format!("{n}");
    if let Some(head) = s.strip_suffix(".0") { head.to_string() } else { s }
}

pub fn id_text(n: Node<'_>, key: &str) -> String {
    let Some(v) = n.get(key) else {
        return String::new();
    };
    if let Some(s) = v.as_str() {
        return s;
    }
    if let Some(x) = v.as_f64() { plain(x) } else { String::new() }
}
impl Table {
    pub fn has(&self, column: &str) -> bool {
        self.at.contains_key(column)
    }
}
