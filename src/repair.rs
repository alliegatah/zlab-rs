use crate::*;

pub const NOT_SKILL_STARTS: [&str; 252] = [
    "AbilityCustomEvent_ExSp_To_Attack_ForceTrigger",
    "AbilityCustomEvent_ExSp_To_Evade_ForceTrigger",
    "AbilityCustomEvent_QTE_To_Attack",
    "AbilityCustomEvent_QTE_To_Attack_ForceTrigger",
    "AbilityCustomEvent_QTE_To_Evade",
    "AbilityCustomEvent_QTE_To_Evade_ForceTrigger",
    "Anton_Clicking",
    "Anton_ExMode",
    "Aria_EnhanceState",
    "Ariel_HervyAttack_Start",
    "Astra_Branch",
    "Astra_Drift",
    "Astra_SingAttack_01",
    "Awakener_Attack_03_01_Bullet_01",
    "Awakener_Combo_02_Dad_Bullet_01",
    "Awakener_Combo_02_Final_Bullet_1",
    "Awakener_Combo_02_Final_Bullet_Alert",
    "Awakener_Combo_03_01_Bullet_01",
    "BanYue_Branch_02_01_Bullet",
    "BanYue_Branch_02_02_Bullet",
    "BanYue_Branch_02_03_Bullet",
    "BanYue_Branch_02_03_Enhance_Bullet",
    "BanYue_Branch_02_04_Bullet",
    "BanYue_Branch_02_04_Enhance_Bullet",
    "BanYue_QuitAngryState",
    "BanYue_Rush_Attack_Bullet",
    "Bangboo_Bangvolver_Attack_BulletType_01",
    "Bangboo_Bangvolver_Attack_BulletType_02",
    "Bangboo_Belion_Attack",
    "Bangboo_BiggestFan_Summon",
    "Bangboo_Birkblick_Attack_01_Laser",
    "Bangboo_Birkblick_Attack_02_Laser",
    "Bangboo_Birkblick_SetFunnel",
    "Bangboo_Devilboo_BulletEmitter",
    "Bangboo_Devilboo_BulletEmitter02",
    "Bangboo_Devilboo_BulletEmitter03",
    "Bangboo_FightingCommon_Teleport",
    "Bangboo_Phantomboo_Attack",
    "Bangboo_Phantomboo_Attack_Manager",
    "Bangboo_Sharkboo_SetTrap",
    "Brujas_AidAttack_ZiBoom",
    "Brujas_BlockManager",
    "Brujas_ExQTE_Bullet_01",
    "ChargeLevelUp_01",
    "ChargeLevelUp_02",
    "Cissia_ExSpecial_Attack",
    "Cissia_ExSpecial_Charge",
    "Corin_Clicking",
    "Corin_SFX_FadeOut",
    "Corin_SpecialSkill",
    "Ellen_Attack_Enhance",
    "Ellen_Card_A_01_Projectile",
    "Ellen_Charge",
    "Ellen_Clicking",
    "Evelyn_CostSP_ExSpecial",
    "Evelyn_Rope_Explode",
    "Graph_NamelessOne_Attack07_Emitter",
    "Graph_NamelessOne_ExAttack_L",
    "Graph_NamelessOne_ExAttack_R_Emitter",
    "Graph_Vivian_QTE",
    "Harumasa_Attack_AimMode_BulletType_01",
    "Harumasa_Attack_ExSpecialSkill_BulletType_01",
    "Harumasa_Attack_Normal_04_BulletType_01",
    "Harumasa_Attack_Normal_05_BulletType_01",
    "Harumasa_Attack_Normal_05_BulletType_01_Enhance",
    "Harumasa_QTE_CreateSavePoint",
    "Harumasa_Upgrade_Attack_ExSpecialSkill_BulletType_01",
    "Harumasa_Upgrade_Attack_ExSpecialSkill_BulletType_02",
    "Harumasa_Upgrade_Attack_ExSpecialSkill_BulletType_03",
    "Jufufu_EXQTE_Bullet_Launcher",
    "Jufufu_Explode_Bullet_Launcher",
    "Jufufu_Normal04_Bullet",
    "Jufufu_QTE_Bullet_Launcher",
    "Jufufu_Spin_Bounce",
    "Kafka_ExQTE_Bullet_Explode",
    "Kafka_ExSp_Katana_01_DelayAttack_01",
    "Kafka_ExSp_Katana_01_DelayAttack_02",
    "Kafka_ExSp_Katana_01_DelayAttack_03",
    "Kafka_ExSp_Katana_02_DelayAttack_01",
    "Kafka_ExSp_Katana_02_DelayAttack_02",
    "Kafka_ExSp_Katana_02_DelayAttack_03",
    "Kafka_ExSpecial_ConsumeSP",
    "Larval_Attack_04_BulletEmitter_End",
    "Larval_Attack_04_Laser_01",
    "Larval_Attack_09_Bullet_01",
    "Larval_Attack_09_Bullet_01_Warning",
    "Lighter_TheGun_Attack_05_04",
    "Lighter_UniqueSkill",
    "Lisa_Attack_AssaultAid_BulletType_01",
    "Lisa_Attack_BeHitAid_BulletType_01",
    "Lisa_Attack_Counter_BulletType_01",
    "Lisa_Attack_ExQTE_BulletType_01",
    "Lisa_Attack_Normal_03_BulletType_01",
    "Lisa_Attack_QTE_BulletType_01",
    "Lisa_Attack_QTE_BulletType_02",
    "Lisa_Attack_QTE_BulletType_03",
    "Lisa_Upgrade_Branch03_Bullet_02",
    "Lisa_Upgrade_Branch03_Bullet_03",
    "Lisa_Upgrade_Branch03_Bullet_Launcher",
    "Longinus_Enhance",
    "Longinus_Normal_Attack_05_Bullet_01",
    "Longinus_Normal_Attack_05_Bullet_03",
    "Longinus_Normal_Attack_05_Bullet_04",
    "Lucia_ExQTE_RecoverArea",
    "Lucia_Summon_BehitAid_Ex_Gragh",
    "Lucia_Summon_ChainAttack_Type01_BulletEff",
    "Lucia_Summon_ChainAttack_Type02_Gragh",
    "Lucia_Summon_ChainAttack_Type03_Gragh",
    "Lucia_Summon_Counter_Ex_Gragh",
    "Lucia_Summon_ExSp_BulletEff",
    "Lucia_Summon_Normal05_Ex_Gragh",
    "Lucia_Summon_Normal05_Gragh",
    "Lucia_Summon_Sp_BulletEff",
    "Lucia_Summon_Sp_Ex_BulletEff",
    "Lucia_TryEnterEnhanceState",
    "Lucy_Wood_BulletType_01",
    "Lucy_Wood_BulletType_02",
    "Lucy_Wood_BulletType_03",
    "Lucy_Wood_Explosion",
    "Lucy_Wood_RandomAngle",
    "Lucy_Wood_Teleport",
    "Lycaon_WeaponTransform",
    "Monster_Common_Death_Effect_End",
    "Monster_Common_Death_MA_End",
    "Monster_Common_Death_Start",
    "Monster_EtherBarrier_Common",
    "Mutant_Attack_07_Bullet_01",
    "Mutant_Attack_07_Bullet_02",
    "Mutant_Attack_07_Bullet_03",
    "NamelessOne_Attack05_Bullet",
    "NamelessOne_ExAttack_Manager",
    "NamelessOne_Weapon_Manager",
    "Norma_Attack_Normal_03_BulletType_01_L",
    "Norma_Attack_Normal_03_BulletType_01_M",
    "Norma_Attack_Normal_03_BulletType_01_R",
    "Norma_ExQTE_Bullet_01",
    "Norma_ExQTE_Bullet_02",
    "Norma_ExQTE_Bullet_03",
    "Norma_ExQTE_Bullet_04",
    "Norma_ExQTE_Bullet_05",
    "Norma_ExQTE_Bullet_06",
    "Norma_ExQTE_Bullet_07",
    "Norma_ExQTE_Bullet_Explode",
    "Norma_ExQTE_Bullet_Interrupt",
    "Norma_Hat_Teleport",
    "Norma_SwitchIn_Attack_CamStretch_02",
    "Nostradamus_BulletType_10_01",
    "Nostradamus_BulletType_10_02",
    "Nostradamus_BulletType_10_03",
    "Nostradamus_BulletType_30_01",
    "Nostradamus_BulletType_30_02",
    "Nostradamus_BulletType_40_01",
    "Nostradamus_BulletType_60_01",
    "Nostradamus_InputCheck",
    "Nostradamus_Reload",
    "Nostradamus_SwitchIn_Attack_CamStretch_02",
    "OnExSummonBackStage",
    "OnExSummonStart",
    "OnExSummonUpgrade",
    "OnProlongSpacebyExQTE",
    "OnProlongSpacebyExsp",
    "OokumaMari_Enhance",
    "Player_AidAttackWitchTime",
    "Player_Hit_Glitch_01",
    "Player_Hit_Glitch_02",
    "Player_Hit_Glitch_03",
    "Player_ThemeSpace_Type_02",
    "Plugboo_Dither_FadeIn",
    "Plugboo_Dither_FadeOut",
    "Promeia_Normal04_01_BulletType_01",
    "Promeia_Special_FinalAttack_02_BulletType_01",
    "Promeia_Special_FinalAttack_02_BulletType_02",
    "Promeia_Special_FinalAttack_02_BulletType_03",
    "Promeia_Special_FinalAttack_02_BulletType_04",
    "Promeia_Special_FinalAttack_02_BulletType_05",
    "Promeia_Special_FinalAttack_02_BulletType_06",
    "Promeia_Special_FinalAttack_02_BulletType_07",
    "Promeia_Special_FinalAttack_02_BulletType_08",
    "Pryce_AssultAid_Graph",
    "Pryce_Branch_CreateWind",
    "Pryce_SpecialSkill",
    "Pyrois_EnhanceNormal03_BulletTypeDispatcher",
    "Pyrois_EnhanceNormal03_BulletTypeDispatcher_ExQTE",
    "Pyrois_PerfectBlock_ApplyMod",
    "RemielleOrigin_Skill01_AirState_Back_BulletEmitter",
    "RemielleOrigin_Skill03_AirState_Start",
    "RemoveRecvoerBlockModifier_Normal_02",
    "RemoveRecvoerBlockModifier_Special_01",
    "Rina_Anastacia_Attack_Branch_02_BulletType_01",
    "Rina_Awaken_Branch_FollowAttack",
    "Rina_Awaken_FollowAttack",
    "Robin_AssaultAid_Bullet_01",
    "Robin_Attack_BeHitAid_Bullet_01",
    "Robin_Attack_Normal_01_BulletEmitter_01",
    "Robin_Attack_Normal_03_Bullet_01",
    "Robin_Attack_Special01_Bullet_01",
    "SPBilly_GetOff_Graph",
    "SPBilly_MotorManager",
    "SPBilly_RiderKick_Explosion_01",
    "SPBilly_RiderKick_Explosion_02",
    "SPBilly_RiderKick_Explosion_Remove",
    "Seed_Attack_Branch_00_BulletEmitter_01",
    "Seed_Attack_Branch_00_BulletEmitter_02",
    "Seed_Attack_Branch_00_BulletEmitter_03",
    "Seed_Attack_Branch_03",
    "Seed_Attack_Branch_03_BulletEmitter_01",
    "Seed_Attack_Branch_03_BulletEmitter_02",
    "Seed_Attack_Branch_03_BulletEmitter_03",
    "Seed_BeHitAttack_Laser_01",
    "Seed_BeHitAttack_Laser_02",
    "Seed_Branch03_Start",
    "Seed_Counter_Laser_01",
    "Seed_Counter_Laser_02",
    "Seed_Normal_03_Bullet",
    "SetAttackIndex_01",
    "Sigrid_Attack_Normal_03_Graph",
    "SpawnSwordOnEnemy",
    "SpawnSwordOnSelf",
    "Summer_Attack_Normal_03_Bullet_01",
    "Transgressor_Attack02_BulletEmitter",
    "Transgressor_Attack06_BulletEmitter",
    "Transgressor_Attack08_Bullet_SlashWave01",
    "Transgressor_Attack08_Bullet_SlashWave02",
    "Transgressor_Attack08_Bullet_SlashWave03",
    "Transgressor_Attack10_Bullet_SlashWave",
    "Transgressor_Clone_Attack10_Bullet_SlashWave",
    "Unagi_Branch_02_Bullet_01",
    "Velina_AttackNormalBullet_05",
    "Velina_NormalAttackBullet_03",
    "Velina_WindRegion",
    "Vivian_UniqueSkill",
    "YiXuan_ExSp_02_BulletType_01",
    "YiXuan_ExSp_Bullet",
    "YiXuan_HPReset",
    "YiXuan_Normal_04_Fu",
    "YiXuan_Normal_04_TaiChi",
    "YiXuan_Normal_04_TaiChi_Enhance",
    "YiXuan_Normal_04_TaiChi_Yuansy",
    "Yidhari_ExSpBullet_L",
    "Yidhari_ExSpBullet_R",
    "Yuzuha_Branch_01_Bullet",
    "Zhenzhen_ApplyProtectTimeModifier",
    "Zhenzhen_Attack_Normal_02_Graph",
    "Zhenzhen_Attack_Normal_P2",
    "Zhenzhen_Attack_Special_P1_01_Graph",
    "Zhenzhen_HandleTargetSwordZone",
    "Zhenzhen_SP01_Start",
    "Zhenzhen_SwitchPhase_EnhanceMode",
    "Zhenzhen_SwitchPhase_EnhanceMode_ExQTE",
    "Zhenzhen_SwitchPhase_ExitEnhanceMode",
    "Zhenzhen_Sword_RefreshActiveCount",
    "Zhenzhen_Sword_ResetActiveCount",
];

pub const REPAIR_ID: &str = "skill-start-event-classes-2026-12-13";

#[derive(Clone)]
pub struct SkillStart {
    pub time: f64,
    pub member: String,
    pub skill: String,
    pub from_animator: bool,
}

#[derive(Clone)]
pub struct Activation {
    pub time: Option<f64>,
    pub by: String,
}

#[derive(Clone)]
pub struct Repair {
    pub starts: Vec<SkillStart>,
    pub casts: Map<usize, Activation>,
}

pub fn table_at(log: Node<'_>, key: &str) -> Option<Table> {
    let node = log.get(key)?;
    let t = Table::from_json(node)?;
    if t.rows.is_empty() { None } else { Some(t) }
}
fn start_key(time: f64, member: &str, skill: &str) -> String {
    format!("{}|{member}|{skill}", (time * 1000.0).round())
}
fn is_repaired(log: Node<'_>) -> bool {
    let Some(list) = log.get("repairs") else {
        return false;
    };
    let it = list.elems();
    for r in it {
        if word(r, "id") == REPAIR_ID {
            return true;
        }
    }
    false
}
fn added_skill(modifier: &str, member: &str) -> &'static str {
    if modifier == "HeavyParryModifer" || modifier == "LightParryModifer" {
        return match member {
            "Kafka" => "Kafka_ParryAid",
            "Robin" => "Robin_ParryAid",
            "Lighter" => "Lighter_ParryAid",
            "Secilia" | "Cecilia" => "Secilia_ParryAid",
            "Sunbringer" => "Sunbringer_ParryAid",
            _ => "",
        };
    }
    if modifier == "Secilia_NoteConsumeModifier" && (member == "Secilia" || member == "Cecilia") { "Secilia_ExSp_Note" } else { "" }
}
impl Repair {
    pub fn of(log: Node<'_>) -> Repair {
        let mut out = Repair { starts: Vec::new(), casts: Map::default() };
        let Some(t) = table_at(log, "skillStarts") else {
            return out;
        };
        let plain_list = if let Some(n) = log.get("skillStarts") { n.is_array() } else { true };
        let untouched = plain_list || is_repaired(log);
        let mut never = Set::<String>::default();
        for n in NOT_SKILL_STARTS {
            let _ = never.insert(n.to_string());
        }
        let mut have = Set::<String>::default();
        let mut dropped = Set::<String>::default();
        for i in 0..t.rows.len() {
            let s = SkillStart {
                time: t.num(i, "time_s").unwrap_or(0.0),
                member: t.text(i, "member"),
                skill: t.text(i, "skill"),
                from_animator: t.text(i, "source") == "animator" && t.text(i, "state") != "exit",
            };
            let key = start_key(s.time, &s.member, &s.skill);
            if !untouched && (t.text(i, "state") == "forced" || never.contains(&s.skill) || s.skill.starts_with("-")) {
                let _ = dropped.insert(key);
                continue;
            }
            let _ = have.insert(key);
            out.starts.push(s);
        }
        if untouched {
            return out;
        }
        let kept = out.starts.len();
        if let Some(spans) = table_at(log, "buffSpans") {
            for i in 0..spans.rows.len() {
                let Some(start) = spans.num(i, "start_s") else {
                    continue;
                };
                let buff = spans.text(i, "buff");
                let at = buff.find(" (").unwrap_or(buff.len());
                if at == buff.len() || !buff.ends_with(")") {
                    continue;
                }
                let member = buff[at + 2..buff.len() - 1].to_string();
                let skill = added_skill(&buff[0..at], &member);
                if skill.is_empty() {
                    continue;
                }
                let key = start_key(start, &member, skill);
                if have.contains(&key) {
                    continue;
                }
                let _ = have.insert(key);
                out.starts.push(SkillStart { time: (start * 1000.0).round() / 1000.0, member, skill: skill.to_string(), from_animator: false });
            }
        }
        if dropped.is_empty() {
            return out;
        }
        let Some(casts) = table_at(log, "casts") else {
            return out;
        };
        let resources = table_at(log, "resourceEvents");
        let switches = table_at(log, "switchIns");
        for i in 0..casts.rows.len() {
            let by = casts.text(i, "activated_by");
            let Some(activated) = casts.num(i, "activated_s") else {
                continue;
            };
            if !by.starts_with("skill start (") || !by.ends_with(")") {
                continue;
            }
            let member = casts.text(i, "member");
            if !dropped.contains(&start_key(activated, &member, &by[13..by.len() - 1])) {
                continue;
            }
            let from = casts.num(i, "time_s").unwrap_or(0.0);
            let end = casts.num(i, "end_s").unwrap_or(0.0);
            let open_ended = casts.text(i, "ended_by") == "next state";
            let mut best: Option<f64> = None;
            for k in 0..kept {
                let s = &out.starts[k];
                if !s.from_animator || s.member != member || s.time < from - 0.020 - 0.0005 {
                    continue;
                }
                if if open_ended { s.time >= end } else { s.time > end } {
                    continue;
                }
                if let Some(b) = best
                    && s.time >= b
                {
                    continue;
                }
                best = Some(s.time);
            }
            let mut act = Activation { time: best, by: if best.is_some() { "skill start".to_string() } else { String::new() } };
            if best.is_none() {
                if let Some(r) = &resources {
                    for k in 0..r.rows.len() {
                        let what = r.text(k, "resource");
                        if what != "Energy" && what != "Adrenaline" && what != "Sharpness" && what != "Decibels" {
                            continue;
                        }
                        let time = r.num(k, "time_s").unwrap_or(0.0);
                        if r.text(k, "member") != member || r.num(k, "change").unwrap_or(0.0) >= 0.0 || time < from - 0.1 {
                            continue;
                        }
                        if if end > from { time > end } else { time >= end } {
                            continue;
                        }
                        act = Activation { time: Some(time), by: format!("{what} spend (proxy)") };
                        break;
                    }
                }
                let kind = casts.text(i, "category");
                if act.time.is_none()
                    && (kind.contains("Chain Attack") || kind.contains("Assist"))
                    && let Some(w) = &switches
                {
                    for k in 0..w.rows.len() {
                        let time = w.num(k, "time_s").unwrap_or(0.0);
                        if w.text(k, "member") == member && time >= from - 0.5 && time <= from + 0.2 {
                            act = Activation { time: Some(time), by: "switch-in (proxy)".to_string() };
                            break;
                        }
                    }
                }
            }
            if let Some(x) = act.time {
                act.time = Some((x * 1000.0).round() / 1000.0);
            }
            out.casts.insert(i, act);
        }
        out
    }
}
