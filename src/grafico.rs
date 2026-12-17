use crate::nucleo::{build_plan, demo_profile, step_name};

/// Wind-down timeline bars for the demo plan, deterministic byte-for-byte.
pub fn chart_svg() -> String {
    let plan = build_plan(&demo_profile()).expect("demo profile is valid");
    let shades = ["#f5b544", "#f0a832", "#e89b3c", "#f7c873", "#d98a2b", "#f2b04e"];
    let height = 120 + plan.steps.len() * 44;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Wind-down routine timeline\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#21102b\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fdf3e3\">ARA 1103 — Wind-down {} to {} ({} min)</text>\n",
        height, plan.start, plan.bedtime, plan.total
    ));
    for (i, s) in plan.steps.iter().enumerate() {
        let y = 76 + i * 44;
        let w = s.duration as f64 / plan.total as f64 * 430.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#f7c873\">{} {}</text>",
            y + 20,
            s.start,
            step_name(s.id, "en")
        ));
        out.push_str(&format!(
            "<rect x=\"560\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"8\" fill=\"{}\"/>",
            y,
            w.max(10.0),
            shades[i % shades.len()]
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} min</text>\n",
            570.0 + w.max(10.0),
            y + 19,
            s.duration
        ));
    }
    out.push_str("</svg>\n");
    out
}
