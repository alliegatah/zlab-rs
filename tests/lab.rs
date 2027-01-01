use loadout_lab::*;
#[cfg(feature = "standalone")]
use std::cmp::Ordering;

fn doc(json: &str) -> Doc {
    Doc::parse(json.as_bytes()).ok().unwrap()
}

fn report_of(log: &str) -> Report {
    Report::build(doc(log).root(), None, &Names::new()).ok().unwrap()
}

fn table_of(json: &str) -> Table {
    Table::from_json(doc(json).root()).unwrap()
}

#[test]
fn names_codenames_spacing_and_case_all_give_the_usual_name() {
    let names = Names::new();
    assert_eq!(names.id("S0Anby"), 1381);
    for alias in ["StarlightBilly", "StarlightBillyKid", "Starlight  Billy"] {
        assert_eq!(names.id(alias), 1531);
    }
    assert!(names.logged("SilverAnby") == "SS - Anby");
    assert!(names.logged(" pan yinhu ") == "Pan Yinhu");
    assert!(names.logged("Yixuan") == "Yi Xuan");
    assert!(names.logged("Somebody New") == "Somebody New");
}

#[test]
fn table_listed_columns_numbers_written_as_text_and_empty_cells() {
    let t = table_of(r#"{"columns":["a","b"],"values":{"a":["x"," 2.5 "]},"rows":[[0,350],[1,null]]}"#);
    assert!(t.text(0, "a") == "x" && t.num(0, "a").is_none());
    assert!(t.num(1, "a") == Some(2.5));
    assert!(t.text(0, "b") == "350");
    assert!(t.is_null(1, "b") && t.text(1, "b").is_empty() && t.num(0, "missing").is_none());
}

#[test]
fn category_the_more_specific_tag_wins() {
    assert!(category_of("AttackQTE|ExQTE") == "Ultimate");
    assert!(category_of("VoidBlood|AttackQTE|ExQTE") == "Ember Scar");
    assert!(category_of("Buff | Burn") == "Burn");
    assert!(category_of("") == "Other" && category_of("None") == "Other");
    assert!(anomaly_ability("Anomaly proc", "Buff|Wind") == "Windswept");
}

#[test]
fn backfill_base_damage_and_its_scaling_stat_come_from_the_logged_factors() {
    let r = report_of(
        r#"{"hits":{"columns":["time_s","damage","damage_mv_pct","dmg_bonus_multiplier","def_multiplier","res_multiplier","crit_multiplier","crit","atk"],"values":{"crit":["Yes"]},"rows":[[1,7200,200,1.5,0.5,0.8,2,0,3000]]}}"#,
    );
    assert!(r.rows[0].base_derived && r.rows[0].scaling_stat == "ATK");
    let base = r.rows[0].base_damage.unwrap_or(0.0);
    assert!(base > 5999.99 && base < 6000.01);
}

#[test]
fn stun_timer_a_window_ends_at_its_own_end_the_next_start_or_the_end_of_the_fight() {
    let t = table_of(
        r#"{"columns":["event","enemy","time_s"],"values":{},"rows":[["start","Boss",10],["end","Boss",22],["start","Boss",50],["start","Boss",60],["start","Add",5]]}"#,
    );
    let w = timer_windows(&t, "Boss", 100.0, f64::INFINITY);
    assert!(w == [Window { start: 10.0, end: 22.0 }, Window { start: 50.0, end: 60.0 }, Window { start: 60.0, end: 100.0 }]);
}

#[test]
fn stun_from_hits_gaps_of_a_second_or_less_join() {
    let r = report_of(
        r#"{"hits":{"columns":["time_s","damage","during_stun"],"values":{"during_stun":["Yes","No"]},"rows":[[1,5,0],[2,5,0],[2.5,5,1],[3,5,0],[5,5,1],[9,5,0]]}}"#,
    );
    assert!(r.stun_windows == [Window { start: 1.0, end: 3.0 }, Window { start: 9.0, end: 9.0 }]);
    assert!(r.stun_seconds == 2.0);
}

#[test]
fn loadout_hits_past_the_end_are_cut_and_other_attackers_are_not_the_team() {
    let log = doc(
        r#"{"durationSeconds":10,"hits":{"columns":["time_s","attacker","damage"],"values":{"attacker":["Anbi","Boss"]},"rows":[[1,0,100],[2,1,7],[10.4,0,50],[11,0,900]]}}"#,
    );
    let loadout = doc(r#"{"avatars":[{"avatar_id":1011}]}"#);
    let r = Report::build(log.root(), Crew::named(log.root(), loadout.root(), &Names::new()).ok().as_ref(), &Names::new()).ok().unwrap();
    assert!(r.total_damage == 150.0 && r.rows.len() == 3);
    assert!(r.cut.as_ref().is_some_and(|c| c.dropped == 1 && c.dropped_damage == 900.0));
    assert!(r.agents.len() == 1 && r.agents[0].agent == "Anby");
}

#[test]
fn nangong_yu_an_abloom_within_0_03_s_of_the_talent04_marker_is_the_m6_vibrato_named_or_not() {
    let r = report_of(
        r#"{"hits":{"columns":["time_s","attacker","damage","client_name","skill_id","ability","attack_tags"],"values":{},"rows":[[1,"Nangong Yu",0,"Attack UniqueSkill Talent04",1,null,null],[1.02,"Nangong Yu",5,null,"anomaly","Abloom (Prodigious Idol)","Abloom"],[1.025,"Nangong Yu",5,null,"anomaly",null,"Abloom"],[2,"Nangong Yu",5,null,"anomaly","Abloom","Abloom"]]}}"#,
    );
    assert!(r.rows[1].ability == "Abloom (Vibrato: Modified)" && r.rows[2].ability == "Abloom");
    assert!(r.rows[2].modified_vibrato && !r.rows[3].modified_vibrato);
}

#[test]
fn source_terms_split_into_a_stat_a_name_and_a_value() {
    let terms = terms_of("CriticalDelta = Woodpecker Electro 0.08 + Set 0.1; Broken; DefenceRatio (x) = Shred -0.2");
    assert!(terms.len() == 3);
    assert!(terms[0] == Term { stat: "CriticalDelta".into(), name: "Woodpecker Electro".into(), value: 0.08 });
    assert!(terms[2] == Term { stat: "DefenceRatio".into(), name: "Shred".into(), value: -0.2 });
}

#[test]
fn an_override_turns_ice_into_frost_only_with_its_variant() {
    assert!(override_of("Actor_OverrideDamageElement=202;VariantElement=1") == Some(Attr::Frost));
    assert!(override_of("OverrideDamageElement=202") == Some(Attr::Ice));
    assert!(override_of("OverrideDamageElement=204").is_none());
}

#[test]
fn ember_scar_shares_follow_the_patch() {
    assert!(EmberShares::at("CNBetaWin3.4.2", 0).skill == 0.65);
    assert!(EmberShares::at("CNBetaWin3.4.3", 0).maim == 0.35);
    assert!(EmberShares::at("", 6).ashfall == 0.8);
}

#[cfg(feature = "standalone")]
#[test]
fn names_sort_as_the_page_lists_them_brackets_digits_then_letters_whatever_their_case() {
    assert!(name_order("[Vortex] Arrow", "Bashful Demon") == Ordering::Less);
    assert!(name_order("Drill Rig - Red Axis", "Drill Rigs") == Ordering::Less);
    assert!(name_order("ice", "Ice-Jade Teapot") == Ordering::Less);
    assert!(name_order("Zanshin", "the Vault") == Ordering::Greater);
}

#[cfg(feature = "standalone")]
#[test]
fn a_change_keeps_two_decimals_and_its_sign() {
    assert!(change_text(44.156) == "+44.16%");
    assert!(change_text(-0.05) == "-0.05%");
    assert!(change_text(0.0) == "0.00%");
}

fn legal(mains: [&str; 3], rolls: Rolls) -> bool {
    legal_rolls(&rolls, &mains.map(|m| Some(MainStat::parse(m))))
}

#[test]
fn a_substat_caps_at_14_less_2_for_each_matching_main_stat() {
    let mains = ["ATK%", "PEN Ratio", "ATK%"];
    assert!(legal(mains, [10.0, 8.0, 10.0, 8.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    assert!(!legal(mains, [10.0, 6.0, 12.0, 8.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    assert!(legal(mains, [14.0, 14.0, 6.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    assert!(!legal(mains, [15.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
}

#[test]
fn at_most_28_rolls_are_added() {
    let mains = ["AP", "DMG%", "ER"];
    assert!(legal(mains, [14.0, 14.0, 6.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    assert!(!legal(mains, [14.0, 14.0, 7.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
}

#[test]
fn two_substats_or_six_rolls_in_a_flat_one_raise_a_matching_cap_by_2() {
    let mains = ["CRIT Rate", "ATK%", "Impact"];
    assert!(legal(mains, [4.0, 2.0, 14.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    assert!(!legal(mains, [4.0, 4.0, 14.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    let mains = ["ATK%", "ATK%", "ER"];
    assert!(legal(mains, [8.0, 6.0, 12.0, 2.0, 2.0, 2.0, 10.0, 2.0, 2.0, 2.0]));
    assert!(!legal(mains, [8.0, 10.0, 12.0, 2.0, 2.0, 2.0, 6.0, 2.0, 2.0, 2.0]));
    assert!(!legal(mains, [6.0, 6.0, 14.0, 2.0, 2.0, 2.0, 10.0, 2.0, 2.0, 2.0]));
}

#[test]
fn uncanonical_main_names_still_enforce_the_matching_substat_cap() {
    assert!(!legal(["Anomaly Proficiency", "DMG%", "ER"], [8.0, 8.0, 8.0, 14.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
    assert!(legal(["Anomaly Proficiency", "DMG%", "ER"], [2.0, 2.0, 14.0, 14.0, 2.0, 2.0, 6.0, 2.0, 2.0, 2.0]));
}

#[test]
fn drive_disc_slots_are_unique_and_in_range() {
    let r = Registry::empty();
    for (slots, valid) in
        [(vec![1, 2, 3, 4, 5, 6], true), (vec![3], true), (vec![1, 1], false), (vec![0], false), (vec![7], false), (vec![1, 2, 3, 4, 5, 6, 1, 2], false)]
    {
        let discs = slots.iter().map(|slot| serde_json::json!({"slot": slot})).collect::<Vec<_>>();
        let loadout = doc(&serde_json::json!({"avatars": [{"drive_discs": discs}]}).to_string());
        assert_eq!(Build::all(loadout.root(), &r).is_ok(), valid);
    }
}

#[cfg(feature = "standalone")]
#[test]
fn trigger_an_m6_run_priced_lower_loses_the_extra_hits_of_m6_and_m4_unless_they_carry_daze() {
    let registry = || Registry::load("data").ok().unwrap();
    let loadout = doc(r#"{"avatars":[{"avatar_id":1361,"mindscape":{"level":6}}]}"#);
    let priced = |daze: f64, level: &str| {
        let log = doc(&format!(
            r#"{{"durationSeconds":10,"hits":{{"columns":["time_s","attacker","target","damage","client_name","skill_id","daze"],"values":{{}},"rows":[[1,"Trigger","Boss",1000,"Attack Normal Charge Loop #01",1361005,1],[1,"Trigger","Boss",50000,"Attack Normal Charge SuperAttack #01",null,0],[5,"Trigger","Boss",3000,"Attack ChainAttack Talent #01",1361023,{daze}]]}}}}"#
        ));
        let lab = Lab::open(Analysis::build(&registry(), log.root(), loadout.root()).ok().unwrap(), registry());
        let (n, picks) = lab.asked(&["--agent=Trigger".to_string(), format!("--mindscape={level}")]).ok().unwrap();
        let view = lab.view(n, picks);
        (view.rows[1].priced.clone(), view.unread.iter().any(|u| u.contains("not taken off")))
    };
    assert_eq!(priced(0.0, "M6"), ("5,400".to_string(), false));
    assert_eq!(priced(0.0, "M5"), ("400".to_string(), false));
    assert_eq!(priced(0.0, "M3"), ("92".to_string(), false));
    assert_eq!(priced(245.0, "M3"), ("392".to_string(), true));
}
