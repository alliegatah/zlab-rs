#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attr {
    Unset,
    Physical,
    Fire,
    Ice,
    Electric,
    Ether,
    Wind,
    Frost,
    AuricInk,
    HonedEdge,
    GenesisFlare,
    Lumiflux,
    Other,
}

impl Attr {
    pub fn of(name: &str) -> Attr {
        match name.trim().to_lowercase().as_str() {
            "" => Attr::Unset,
            "physical" => Attr::Physical,
            "fire" => Attr::Fire,
            "ice" => Attr::Ice,
            "electric" => Attr::Electric,
            "ether" => Attr::Ether,
            "wind" => Attr::Wind,
            "frost" | "frostbite" => Attr::Frost,
            "auric" | "auric inc" | "auric ink" => Attr::AuricInk,
            "honed" | "honed edge" => Attr::HonedEdge,
            "genesis" | "genesisflare" | "genesis flare" => Attr::GenesisFlare,
            "lumiflux" => Attr::Lumiflux,
            _ => Attr::Other,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Attr::Unset => "",
            Attr::Physical => "physical",
            Attr::Fire => "fire",
            Attr::Ice => "ice",
            Attr::Electric => "electric",
            Attr::Ether => "ether",
            Attr::Wind => "wind",
            Attr::Frost => "frost",
            Attr::AuricInk => "auric ink",
            Attr::HonedEdge => "honed edge",
            Attr::GenesisFlare => "genesis flare",
            Attr::Lumiflux => "lumiflux",
            Attr::Other => "other",
        }
    }

    pub fn base(self) -> Attr {
        match self {
            Attr::Frost => Attr::Ice,
            Attr::AuricInk => Attr::Ether,
            Attr::HonedEdge => Attr::Physical,
            Attr::GenesisFlare => Attr::Fire,
            _ => self,
        }
    }

    pub fn on_hit(self, agent: Attr) -> Attr {
        if self == Attr::Unset || (agent.base() == self && agent != self) { agent } else { self }
    }

    pub fn reaches(self, a: Attr) -> bool {
        self == a || self == a.base()
    }

    pub fn for_damage(self) -> Attr {
        if self == Attr::Frost { Attr::Ice } else { self }
    }
}
