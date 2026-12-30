use crate::*;

pub fn option(args: &[String], name: &str) -> String {
    let head = format!("--{name}=");
    for x in args {
        if x.starts_with(&head) {
            return x[head.len()..x.len()].to_string();
        }
    }
    String::new()
}
impl Report {
    pub fn table(&self) -> String {
        let mut out = format!("{}  {} s  {} damage\n", self.fought, plain(self.duration_sec), count(self.total_damage));
        if let Some(c) = self.cut {
            out.push_str(&format!("{} hits after the battle ended left out\n", c.dropped));
        }
        out.push_str(&format!("\n{}{}{}{}{}\n", left("Agent", 18), right("Damage", 14), right("Share", 8), right("Hits", 7), right("In Stun", 9)));
        for a in &self.agents {
            out.push_str(&left(&a.agent, 18));
            out.push_str(&right(&count(a.damage), 14));
            out.push_str(&right(&percent(a.damage, self.total_damage), 8));
            out.push_str(&right(&format!("{}", a.hits), 7));
            out.push_str(&right(&percent(a.stun_damage, a.damage), 9));
            out.push('\n');
        }
        out.push_str(&format!("\n{}{}{}\n", left("Anomaly", 32), right("Damage", 14), right("Hits", 7)));
        for a in &self.anomalies {
            out.push_str(&format!(
                "{}{}{}\n",
                left(&format!("{} {}", a.category, a.detail), 32),
                right(&count(a.damage), 14),
                right(&format!("{}", a.hits), 7)
            ));
        }
        out.push_str(&format!("\nStunned {} of the fight, {} windows\n", percent(self.stun_seconds, self.duration_sec), self.stun_windows.len()));
        out.clone()
    }
}

fn percent(part: f64, whole: f64) -> String {
    if whole <= 0.0 {
        return "-".to_string();
    }
    let tenths = (part / whole * 1000.0).round() as usize;
    format!("{}.{}%", tenths / 10, tenths % 10)
}
pub fn count(n: f64) -> String {
    let digits = format!("{}", n.round() as usize);
    let mut out = String::new();
    for i in 0..digits.len() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push_str(&digits[i..i + 1]);
    }
    out.clone()
}
pub fn left(s: &str, width: usize) -> String {
    if s.len() < width { format!("{s}{}", " ".repeat(width - s.len())) } else { s.to_string() }
}
pub fn right(s: &str, width: usize) -> String {
    if s.len() < width { format!("{}{s}", " ".repeat(width - s.len())) } else { format!(" {s}") }
}
