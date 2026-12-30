use crate::*;

pub const ALIASES: [(&str, &str); 36] = [
    ("soldier 0 - anby", "SS - Anby"),
    ("soldier 0 anby", "SS - Anby"),
    ("s0 - anby", "SS - Anby"),
    ("silver anby", "SS - Anby"),
    ("silveranby", "SS - Anby"),
    ("spbilly", "Billy SP"),
    ("starlight - billy", "Billy SP"),
    ("starlight billy", "Billy SP"),
    ("starlight - billy kid", "Billy SP"),
    ("hugo", "Hugo Vlad"),
    ("hugovlad", "Hugo Vlad"),
    ("astra", "Astra Yao"),
    ("yinhu", "Pan Yinhu"),
    ("panyinhu", "Pan Yinhu"),
    ("manato", "Komano Manato"),
    ("norano", "Komano Manato"),
    ("yixuan", "Yi Xuan"),
    ("qingyi", "Qingyi"),
    ("nangongyu", "Nangong Yu"),
    ("zhuyuan", "Zhu Yuan"),
    ("jufufu", "Ju Fufu"),
    ("anbi", "Anby"),
    ("aokaku", "Soukaku"),
    ("azural", "Dialyn"),
    ("brujas", "Orphie & Magus"),
    ("clara", "Piper"),
    ("lisa", "Grace"),
    ("longinus", "Soldier 11"),
    ("ookumamari", "Koleda"),
    ("tsubaki", "Nekomata"),
    ("unagi", "Miyabi"),
    ("zhenzhen", "Ye Shunguang"),
    ("summer", "Sunna"),
    ("pryce", "Roxy"),
    ("nostradamus", "Nicole"),
    ("secilia", "Cecilia"),
];

pub const AGENTS: [&str; 67] = [
    "Alice",
    "Anby",
    "Anton",
    "Aria",
    "Astra Yao",
    "Banyue",
    "Ben",
    "Billy",
    "Billy SP",
    "Burnice",
    "Caesar",
    "Cecilia",
    "Cissia",
    "Claret",
    "Corin",
    "Dialyn",
    "Ellen",
    "Evelyn",
    "Grace",
    "Harumasa",
    "Hugie",
    "Hugo Vlad",
    "Jane",
    "Ju Fufu",
    "Kafka",
    "Koleda",
    "Komano Manato",
    "Lighter",
    "Lucia",
    "Lucy",
    "Lycaon",
    "Miyabi",
    "Nangong Yu",
    "Nekomata",
    "Nicole",
    "Norma",
    "Orphie & Magus",
    "Pan Yinhu",
    "Piper",
    "Phoenix",
    "Promeia",
    "Pulchra",
    "Pyrois",
    "Qingyi",
    "Remielle",
    "Rina",
    "Robin",
    "Roxy",
    "SS - Anby",
    "Seed",
    "Seth",
    "Severian",
    "Sigrid",
    "Soldier 11",
    "Soukaku",
    "Sunbringer",
    "Sunna",
    "Trigger",
    "Velina",
    "Vivian",
    "Yanagi",
    "Ye Shunguang",
    "Yi Xuan",
    "Yidhari",
    "Yuzuha",
    "Zhao",
    "Zhu Yuan",
];

pub const AGENT_IDS: [(usize, &str); 133] = [
    (1011, "Anby"),
    (1011, "Anby Demara"),
    (1011, "Anbi"),
    (1021, "Nekomata"),
    (1021, "Nekomiya Mana"),
    (1021, "Tsubaki"),
    (1031, "Nicole"),
    (1031, "Nicole Demara"),
    (1031, "Nostradamus"),
    (1041, "Soldier 11"),
    (1041, "Longinus"),
    (1051, "Yidhari"),
    (1051, "Yidhari Murphy"),
    (1061, "Corin"),
    (1061, "Corin Wickes"),
    (1071, "Caesar"),
    (1071, "Caesar King"),
    (1081, "Billy"),
    (1081, "Billy Kid"),
    (1091, "Miyabi"),
    (1091, "Hoshimi Miyabi"),
    (1091, "Unagi"),
    (1101, "Koleda"),
    (1101, "Koleda Belobog"),
    (1101, "Ookumamari"),
    (1111, "Anton"),
    (1111, "Anton Ivanov"),
    (1121, "Ben"),
    (1121, "Ben Bigger"),
    (1131, "Soukaku"),
    (1131, "Aokaku"),
    (1141, "Lycaon"),
    (1141, "Von Lycaon"),
    (1151, "Lucy"),
    (1151, "Luciana de Montefio"),
    (1161, "Lighter"),
    (1171, "Burnice"),
    (1171, "Burnice White"),
    (1181, "Grace"),
    (1181, "Grace Howard"),
    (1181, "Lisa"),
    (1191, "Ellen"),
    (1191, "Ellen Joe"),
    (1201, "Harumasa"),
    (1201, "Asaba Harumasa"),
    (1211, "Rina"),
    (1211, "Alexandrina Sebastiane"),
    (1211, "Alexandrina Sebastiane (Rina)"),
    (1221, "Yanagi"),
    (1221, "Tsukishiro Yanagi"),
    (1241, "Zhu Yuan"),
    (1251, "Qingyi"),
    (1261, "Jane"),
    (1261, "Jane Doe"),
    (1271, "Seth"),
    (1271, "Seth Lowell"),
    (1281, "Piper"),
    (1281, "Piper Wheel"),
    (1281, "Clara"),
    (1291, "Hugo Vlad"),
    (1291, "Hugo"),
    (1301, "Orphie & Magus"),
    (1301, "Orphie Magnusson & Magus"),
    (1301, "Brujas"),
    (1311, "Astra Yao"),
    (1311, "Astra"),
    (1321, "Evelyn"),
    (1321, "Evelyn Chevalier"),
    (1331, "Vivian"),
    (1331, "Vivian Banshee"),
    (1341, "Zhao"),
    (1341, "XiaoZhao"),
    (1351, "Pulchra"),
    (1351, "Pulchra Fellini"),
    (1361, "Trigger"),
    (1371, "Yi Xuan"),
    (1371, "Yixuan"),
    (1381, "SS - Anby"),
    (1381, "Soldier 0 - Anby"),
    (1381, "Soldier0Anby"),
    (1381, "S0 - Anby"),
    (1381, "Silver Anby"),
    (1391, "Ju Fufu"),
    (1401, "Alice"),
    (1401, "Alice Thymefield"),
    (1411, "Yuzuha"),
    (1411, "Ukinami Yuzuha"),
    (1421, "Pan Yinhu"),
    (1421, "Yinhu"),
    (1431, "Ye Shunguang"),
    (1431, "Zhenzhen"),
    (1441, "Komano Manato"),
    (1441, "Manato"),
    (1441, "Norano"),
    (1451, "Lucia"),
    (1451, "Lucia Elowen"),
    (1461, "Seed"),
    (1471, "Banyue"),
    (1481, "Dialyn"),
    (1481, "Azural"),
    (1491, "Sunna"),
    (1491, "Summer"),
    (1501, "Aria"),
    (1511, "Nangong Yu"),
    (1521, "Cissia"),
    (1531, "Billy SP"),
    (1531, "Starlight Billy"),
    (1531, "Starlight - Billy"),
    (1531, "Starlight - Billy Kid"),
    (1531, "SPBilly"),
    (1541, "Promeia"),
    (1551, "Pyrois"),
    (1561, "Velina"),
    (1561, "Velina Airgid"),
    (1571, "Norma"),
    (1571, "Norma Hollowell"),
    (1581, "Remielle"),
    (1581, "Remielle Dan"),
    (1591, "Sigrid"),
    (1591, "Sigrid de L'Azur"),
    (1601, "Sunbringer"),
    (1611, "Claret"),
    (1611, "Claret Flint"),
    (1621, "Roxy"),
    (1621, "Pryce"),
    (1631, "Severian"),
    (1631, "Severian Lowell"),
    (1641, "Phoenix"),
    (1651, "Kafka"),
    (1661, "Robin"),
    (1671, "Cecilia"),
    (1671, "Secilia"),
    (1691, "Hugie"),
];

#[derive(Clone)]
pub struct Names {
    pub alias: Map<String, String>,
    pub spelled: Map<String, String>,
    pub ids: Map<String, usize>,
    pub known: Map<usize, String>,
}

impl Default for Names {
    fn default() -> Self {
        Self::new()
    }
}

impl Names {
    pub fn new() -> Names {
        let mut names = Names { alias: Map::default(), spelled: Map::default(), ids: Map::default(), known: Map::default() };
        for name in AGENTS {
            names.learn_spelling(name);
        }
        for pair in ALIASES {
            names.alias.insert(pair.0.to_string(), pair.1.to_string());
            names.learn_spelling(pair.1);
        }
        for pair in AGENT_IDS {
            names.learn(pair.0, pair.1);
        }
        names
    }

    fn learn_spelling(&mut self, name: &str) {
        let key = fold(name);
        if !self.spelled.contains_key(&key) {
            self.spelled.insert(key, name.to_string());
        }
    }

    pub fn learn(&mut self, id: usize, name: &str) {
        let key = agent_key(name);
        if id == 0 || key.is_empty() || self.ids.contains_key(&key) {
            return;
        }
        self.ids.insert(key, id);
        if !self.known.contains_key(&id) {
            self.known.insert(id, name.to_string());
        }
    }

    pub fn logged(&self, name: &str) -> String {
        let raw = name.trim();
        let named = self.alias.get(&raw.to_lowercase()).cloned().unwrap_or_else(|| raw.to_string());
        self.spelled.get(&fold(&named)).cloned().unwrap_or_else(|| named.clone())
    }

    pub fn id(&self, name: &str) -> usize {
        if let Some(id) = self.ids.get(&agent_key(name)).copied() {
            return id;
        }
        self.ids.get(&agent_key(&self.logged(name))).copied().unwrap_or(0)
    }

    pub fn of(&self, id: usize) -> String {
        self.known.get(&id).cloned().unwrap_or_default()
    }

    pub fn canonical(&self, name: &str) -> String {
        self.known.get(&self.id(name)).cloned().unwrap_or_else(|| self.logged(name))
    }

    pub fn same(&self, a: &str, b: &str) -> bool {
        let x = a.to_lowercase();
        let y = b.to_lowercase();
        if x.is_empty() || y.is_empty() {
            return false;
        }
        if x == y {
            return true;
        }
        let i = self.id(a);
        let j = self.id(b);
        if i != 0 && j != 0 {
            return i == j;
        }
        x.starts_with(&y) || y.starts_with(&x)
    }
}

pub fn agent_key(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let code: u32 = c as u32;
        if code < 128 && c.is_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        }
    }
    out.clone()
}
pub fn fold(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
        }
    }
    out.clone()
}
