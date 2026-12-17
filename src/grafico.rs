use crate::nucleo::{diagnose, Stage};

/// Funnel bars per stage (width = entered, fuchsia = bottleneck),
/// deterministic byte-for-byte.
pub fn chart_svg(stages: &[Stage]) -> String {
    let d = diagnose(stages).expect("demo stages are valid");
    let max_entered = d.stages.iter().map(|s| s.entered).max().unwrap_or(1) as f64;
    let height = 120 + d.stages.len() * 62;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Hiring funnel by stage\">\n",
        height));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#1a0518\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fdf4ff\">ARA 1271 — Hiring funnel (health {:.2}, bottleneck {})</text>\n",
        height, d.health, d.bottleneck));
    for (i, s) in d.stages.iter().enumerate() {
        let y = 78 + i * 62;
        let w = s.entered as f64 / max_entered * 430.0;
        let color = if s.is_bottleneck { "#e879f9" } else { "#a21caf" };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#f5d0fe\">{}</text>",
            y + 22, s.name));
        out.push_str(&format!(
            "<rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, color));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} entered · {:.1}% pass · {:.1} d{}</text>\n",
            242.0 + w, y + 22, s.entered, s.conversion * 100.0, s.avg_days,
            if s.is_bottleneck { " · BOTTLENECK" } else { "" }));
    }
    out.push_str("</svg>\n");
    out
}
