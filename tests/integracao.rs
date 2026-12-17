use ara1103::grafico::chart_svg;
use ara1103::json::parse_profile;
use ara1103::nucleo::{
    adequacy, build_plan, demo_profile, plan_json, recommended_minutes, step_name, Profile,
};
use ara1103::web::PAGE;

fn profile(bedtime: &str, minutes: u32, tension: u32, needs: &[&str]) -> Profile {
    Profile {
        bedtime: bedtime.into(),
        minutes,
        tension,
        needs: needs.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn demo_plan_shape() {
    let plan = build_plan(&demo_profile()).unwrap();
    assert_eq!(plan.start, "21:45");
    assert_eq!(plan.bedtime, "23:00");
    assert_eq!(plan.total, 75);
    assert_eq!(plan.steps.first().unwrap().id, "dim_lights");
    assert_eq!(plan.steps.last().unwrap().id, "lights_out");
    assert_eq!(plan.steps.iter().map(|s| s.duration).sum::<u32>(), 75);
    // Tension 7 pulls in stretching, journal and a longer breathing step.
    let ids: Vec<&str> = plan.steps.iter().map(|s| s.id).collect();
    for id in ["screens_off", "warm_shower", "stretching", "journal", "breathing", "reading"] {
        assert!(ids.contains(&id), "missing {id}");
    }
    assert_eq!(plan.recommended, 72);
    assert_eq!(plan.adequacy, "enough");
    assert!(plan.tips.contains(&"tip_professional"));
}

#[test]
fn steps_are_contiguous_and_end_at_bedtime() {
    let plan = build_plan(&profile("22:30", 60, 3, &["reading"])).unwrap();
    assert_eq!(plan.start, "21:30");
    let last = plan.steps.last().unwrap();
    // Last step ends exactly at lights-out.
    let last_start = ara1103::nucleo::parse_clock(&last.start).unwrap();
    assert_eq!(last_start + last.duration, 22 * 60 + 30);
}

#[test]
fn scaling_sums_exactly() {
    for minutes in [15, 20, 33, 45, 60, 90, 120, 180, 240] {
        let plan = build_plan(&profile("23:15", minutes, 5, &["screens_off", "reading", "warm_shower"]))
            .unwrap();
        assert_eq!(plan.steps.iter().map(|s| s.duration).sum::<u32>(), minutes, "{minutes}");
        assert!(plan.steps.iter().all(|s| s.duration >= 2));
    }
}

#[test]
fn short_window_drops_low_priority_steps() {
    let all = [
        "screens_off", "prep_tomorrow", "warm_shower", "warm_drink", "stretching", "journal",
        "breathing", "reading", "cool_room",
    ];
    let plan = build_plan(&profile("23:00", 15, 8, &all)).unwrap();
    assert!(plan.steps.len() <= 7);
    assert_eq!(plan.steps.iter().map(|s| s.duration).sum::<u32>(), 15);
    let ids: Vec<&str> = plan.steps.iter().map(|s| s.id).collect();
    assert!(ids.contains(&"dim_lights") && ids.contains(&"lights_out"));
    assert!(!ids.contains(&"warm_drink")); // lowest priority goes first
}

#[test]
fn wraps_past_midnight() {
    let plan = build_plan(&profile("00:30", 60, 2, &[])).unwrap();
    assert_eq!(plan.start, "23:30");
    assert_eq!(plan.bedtime, "00:30");
}

#[test]
fn tension_drives_recommendation_and_steps() {
    assert_eq!(recommended_minutes(0), 30);
    assert_eq!(recommended_minutes(10), 90);
    assert_eq!(adequacy(30, 10), "short");
    assert_eq!(adequacy(90, 10), "enough");
    assert_eq!(adequacy(180, 0), "generous");
    let calm = build_plan(&profile("23:00", 45, 1, &[])).unwrap();
    assert_eq!(calm.steps.len(), 2); // just dim_lights + lights_out
    let wired = build_plan(&profile("23:00", 90, 9, &[])).unwrap();
    let ids: Vec<&str> = wired.steps.iter().map(|s| s.id).collect();
    for id in ["stretching", "journal", "breathing"] {
        assert!(ids.contains(&id), "missing {id}");
    }
    assert!(wired.tips.contains(&"tip_breathing"));
    assert!(wired.tips.contains(&"tip_screens"));
}

#[test]
fn errors() {
    assert!(build_plan(&profile("25:00", 60, 5, &[])).is_err());
    assert!(build_plan(&profile("23:00", 10, 5, &[])).is_err());
    assert!(build_plan(&profile("23:00", 60, 11, &[])).is_err());
    assert!(build_plan(&profile("23:00", 60, 5, &["magic_pill"])).is_err());
    assert!(parse_profile("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/rotina.json").unwrap();
    let p = parse_profile(&raw).unwrap();
    assert_eq!(p.bedtime, "23:00");
    assert_eq!(p.needs.len(), 7);
    let plan = build_plan(&p).unwrap();
    let json = plan_json(&plan);
    assert!(json.contains("\"agent\":\"ara1103\""));
    assert!(json.contains("\"start\":\"21:45\""));
    assert!(json.contains("\"id\":\"lights_out\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("21:45"));
    assert!(chart_svg().contains("In bed, lamp off"));
}

#[test]
fn step_names_trilingual() {
    for id in ["dim_lights", "breathing", "lights_out"] {
        let en = step_name(id, "en");
        assert_ne!(en, step_name(id, "pt"));
        assert_ne!(en, step_name(id, "es"));
    }
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1103-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every dictionary key must exist exactly once per language (en/pt/es).
    for key in [
        "title", "subtitle", "lightsOut", "startAt", "totalMin", "recommended", "formTitle",
        "bedtime", "minutes", "tension", "needs", "build", "checklist", "tipsTitle", "progress",
        "doneAll", "minUnit", "short", "enough", "generous", "ok", "err", "limits",
        "dim_lights", "screens_off", "prep_tomorrow", "warm_shower", "warm_drink", "stretching",
        "journal", "breathing", "reading", "cool_room", "lights_out",
        "tip_start_earlier", "tip_screens", "tip_breathing", "tip_consistent", "tip_professional",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
