//! Core of ARA 1103 Healthy Sleep Support: builds a timed wind-down routine
//! from a target bedtime, the minutes available, a tension level (0-10) and
//! the needs the person picked. Practical support only — no diagnosis.

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub bedtime: String, // "HH:MM", lights-out target
    pub minutes: u32,    // minutes available for the wind-down, 15..=240
    pub tension: u32,    // 0..=10, how wired the person feels
    pub needs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: &'static str,
    pub start: String, // "HH:MM"
    pub duration: u32, // minutes
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub bedtime: String,
    pub start: String,
    pub total: u32,
    pub recommended: u32,
    pub adequacy: &'static str, // short|enough|generous
    pub steps: Vec<Step>,
    pub tips: Vec<&'static str>,
}

/// Optional steps the person can ask for (also the accepted `needs` values).
pub const NEEDS: [&str; 9] = [
    "screens_off",
    "prep_tomorrow",
    "warm_shower",
    "warm_drink",
    "stretching",
    "journal",
    "breathing",
    "reading",
    "cool_room",
];

struct Template {
    id: &'static str,
    ideal: u32,
    priority: u32, // higher survives when time is very short
    always: bool,
}

/// The wind-down sequence, in order. Breathing grows with tension.
fn templates(p: &Profile) -> Vec<Template> {
    let has = |id: &str| p.needs.iter().any(|n| n == id);
    let mut v = vec![Template { id: "dim_lights", ideal: 5, priority: 100, always: true }];
    if has("screens_off") {
        v.push(Template { id: "screens_off", ideal: 5, priority: 80, always: false });
    }
    if has("prep_tomorrow") {
        v.push(Template { id: "prep_tomorrow", ideal: 10, priority: 40, always: false });
    }
    if has("warm_shower") {
        v.push(Template { id: "warm_shower", ideal: 15, priority: 60, always: false });
    }
    if has("warm_drink") {
        v.push(Template { id: "warm_drink", ideal: 8, priority: 30, always: false });
    }
    if has("stretching") || p.tension >= 6 {
        v.push(Template { id: "stretching", ideal: 10, priority: 55, always: false });
    }
    if has("journal") || p.tension >= 7 {
        v.push(Template { id: "journal", ideal: 10, priority: 65, always: false });
    }
    if has("breathing") || p.tension >= 4 {
        v.push(Template { id: "breathing", ideal: 5 + p.tension, priority: 90, always: false });
    }
    if has("reading") {
        v.push(Template { id: "reading", ideal: 20, priority: 50, always: false });
    }
    if has("cool_room") {
        v.push(Template { id: "cool_room", ideal: 5, priority: 35, always: false });
    }
    v.push(Template { id: "lights_out", ideal: 3, priority: 100, always: true });
    v
}

pub fn parse_clock(s: &str) -> Result<u32, String> {
    let (hs, ms) = s.split_once(':').ok_or("bedtime must be HH:MM")?;
    let h: u32 = hs.parse().map_err(|_| "bedtime must be HH:MM")?;
    let m: u32 = ms.parse().map_err(|_| "bedtime must be HH:MM")?;
    if h > 23 || m > 59 || hs.len() > 2 || ms.len() != 2 {
        return Err("bedtime must be HH:MM".into());
    }
    Ok(h * 60 + m)
}

pub fn fmt_clock(mins: i64) -> String {
    let m = mins.rem_euclid(1440);
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// Minutes a wind-down of this tension level ideally gets.
pub fn recommended_minutes(tension: u32) -> u32 {
    30 + tension * 6
}

pub fn adequacy(minutes: u32, tension: u32) -> &'static str {
    let rec = recommended_minutes(tension) as f64;
    let ratio = minutes as f64 / rec;
    if ratio < 0.75 {
        "short"
    } else if ratio <= 1.25 {
        "enough"
    } else {
        "generous"
    }
}

/// Scale ideal durations so they sum exactly to `minutes` (each >= 2).
fn scale(templates: &[Template], minutes: u32) -> Vec<u32> {
    let ideal_sum: u32 = templates.iter().map(|t| t.ideal).sum();
    let mut durs: Vec<u32> = templates
        .iter()
        .map(|t| ((t.ideal as f64 * minutes as f64 / ideal_sum as f64).floor() as u32).max(2))
        .collect();
    // Hand leftover minutes to the longest-ideal steps, in order, cyclically.
    let mut order: Vec<usize> = (0..templates.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(templates[i].ideal));
    let mut k = 0;
    while durs.iter().sum::<u32>() < minutes {
        durs[order[k % order.len()]] += 1;
        k += 1;
    }
    while durs.iter().sum::<u32>() > minutes {
        // Take from the currently longest step that stays >= 2.
        let i = (0..durs.len())
            .filter(|&i| durs[i] > 2)
            .max_by_key(|&i| durs[i])
            .expect("fits after dropping");
        durs[i] -= 1;
    }
    durs
}

pub fn build_plan(p: &Profile) -> Result<Plan, String> {
    let bed = parse_clock(&p.bedtime)? as i64;
    if !(15..=240).contains(&p.minutes) {
        return Err("minutes must be 15..240".into());
    }
    if p.tension > 10 {
        return Err("tension must be 0..10".into());
    }
    for n in &p.needs {
        if !NEEDS.contains(&n.as_str()) {
            return Err(format!("unknown need: {n}"));
        }
    }
    let mut tpls = templates(p);
    // Very short window: drop lowest-priority optional steps until each
    // remaining step can still get at least 2 minutes.
    while (tpls.len() as u32) * 2 > p.minutes {
        let drop = tpls
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.always)
            .min_by_key(|(_, t)| t.priority)
            .map(|(i, _)| i)
            .ok_or("not enough minutes")?;
        tpls.remove(drop);
    }
    let durs = scale(&tpls, p.minutes);
    let start = bed - p.minutes as i64;
    let mut cursor = start;
    let mut steps = Vec::new();
    for (t, d) in tpls.iter().zip(durs.iter()) {
        steps.push(Step { id: t.id, start: fmt_clock(cursor), duration: *d });
        cursor += *d as i64;
    }
    let mut tips = Vec::new();
    if adequacy(p.minutes, p.tension) == "short" {
        tips.push("tip_start_earlier");
    }
    if !p.needs.iter().any(|n| n == "screens_off") {
        tips.push("tip_screens");
    }
    if p.tension >= 7 {
        tips.push("tip_breathing");
    }
    tips.push("tip_consistent");
    tips.push("tip_professional");
    Ok(Plan {
        bedtime: fmt_clock(bed),
        start: fmt_clock(start),
        total: p.minutes,
        recommended: recommended_minutes(p.tension),
        adequacy: adequacy(p.minutes, p.tension),
        steps,
        tips,
    })
}

pub fn demo_profile() -> Profile {
    Profile {
        bedtime: "23:00".into(),
        minutes: 75,
        tension: 7,
        needs: ["screens_off", "prep_tomorrow", "warm_shower", "journal", "breathing", "reading", "cool_room"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
    }
}

/// Localized step names for the CLI (the web page has its own dictionary).
pub fn step_name(id: &str, lang: &str) -> &'static str {
    match (id, lang) {
        ("dim_lights", "pt") => "Diminuir as luzes da casa",
        ("dim_lights", "es") => "Bajar las luces de casa",
        ("dim_lights", _) => "Dim the house lights",
        ("screens_off", "pt") => "Desligar telas e deixar o celular carregando longe",
        ("screens_off", "es") => "Apagar pantallas y dejar el móvil cargando lejos",
        ("screens_off", _) => "Screens off, phone charging far away",
        ("prep_tomorrow", "pt") => "Preparar o amanhã: roupa, bolsa e lista curta",
        ("prep_tomorrow", "es") => "Preparar mañana: ropa, bolso y lista corta",
        ("prep_tomorrow", _) => "Prep tomorrow: clothes, bag, short list",
        ("warm_shower", "pt") => "Banho morno sem pressa",
        ("warm_shower", "es") => "Ducha tibia sin prisa",
        ("warm_shower", _) => "Warm shower, no rush",
        ("warm_drink", "pt") => "Bebida quente sem cafeína",
        ("warm_drink", "es") => "Bebida caliente sin cafeína",
        ("warm_drink", _) => "Warm caffeine-free drink",
        ("stretching", "pt") => "Alongamento leve, sem esforço",
        ("stretching", "es") => "Estiramiento suave, sin esfuerzo",
        ("stretching", _) => "Gentle stretching, no strain",
        ("journal", "pt") => "Esvaziar a cabeça no papel: pendências e preocupações",
        ("journal", "es") => "Vaciar la cabeza en papel: pendientes y preocupaciones",
        ("journal", _) => "Brain-dump on paper: loose ends and worries",
        ("breathing", "pt") => "Respiração lenta: inspirar 4, expirar 6",
        ("breathing", "es") => "Respiración lenta: inhalar 4, exhalar 6",
        ("breathing", _) => "Slow breathing: in for 4, out for 6",
        ("reading", "pt") => "Leitura leve em papel, luz baixa",
        ("reading", "es") => "Lectura ligera en papel, luz baja",
        ("reading", _) => "Light paper reading, low light",
        ("cool_room", "pt") => "Quarto fresco, escuro e silencioso",
        ("cool_room", "es") => "Cuarto fresco, oscuro y silencioso",
        ("cool_room", _) => "Cool, dark, quiet bedroom",
        ("lights_out", "pt") => "Na cama, abajur apagado",
        ("lights_out", "es") => "En la cama, lámpara apagada",
        ("lights_out", _) => "In bed, lamp off",
        _ => "—",
    }
}

pub fn plan_json(plan: &Plan) -> String {
    let steps: Vec<String> = plan
        .steps
        .iter()
        .map(|s| format!("{{\"id\":\"{}\",\"start\":\"{}\",\"duration\":{}}}", s.id, s.start, s.duration))
        .collect();
    let tips: Vec<String> = plan.tips.iter().map(|t| format!("\"{t}\"")).collect();
    format!(
        "{{\"agent\":\"ara1103\",\"date\":\"2026-12-17\",\"bedtime\":\"{}\",\"start\":\"{}\",\"total\":{},\"recommended\":{},\"adequacy\":\"{}\",\"steps\":[{}],\"tips\":[{}]}}",
        plan.bedtime,
        plan.start,
        plan.total,
        plan.recommended,
        plan.adequacy,
        steps.join(","),
        tips.join(",")
    )
}
