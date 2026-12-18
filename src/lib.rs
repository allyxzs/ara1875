pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
pub use grafico::grafico_svg;
pub use nucleo::{analyze, Result};
pub use web::PAGE;
pub const AGENT: &str = "ara1875";
pub const PORT: u16 = 18750;
pub const ACCENT: &str = "#38bdf8";
pub const METRIC_LABEL: &str = "Viewpoint score";
pub const DEMO_JSON: &str = r#"{"departure_hour": 9, "segments": [{"name": "Cliff Gate", "km": 18, "viewpoint": 92, "tide_safe_from": 7, "tide_safe_until": 17, "exposure": 80, "parking": 12}, {"name": "Harbour Bend", "km": 12, "viewpoint": 78, "tide_safe_from": 6, "tide_safe_until": 19, "exposure": 35, "parking": 40}, {"name": "Dune Straight", "km": 22, "viewpoint": 64, "tide_safe_from": 8, "tide_safe_until": 16, "exposure": 55, "parking": 25}, {"name": "Lighthouse Point", "km": 9, "viewpoint": 97, "tide_safe_from": 9, "tide_safe_until": 15, "exposure": 70, "parking": 8}, {"name": "Estuary Crossing", "km": 15, "viewpoint": 71, "tide_safe_from": 7, "tide_safe_until": 18, "exposure": 28, "parking": 55}]}"#;
pub fn demo_result() -> Result { analyze(&json::parse(DEMO_JSON).expect("demo json")) }
pub fn analyze_str(text: &str) -> std::result::Result<Result, String> {
    Ok(analyze(&json::parse(text)?))
}
pub fn demo_text() -> String {
    let r = demo_result();
    let mut s = format!("ARA 1875 — Coastal Road Planner (demo, 2026-12-18)\n");
    for i in &r.items {
        s += &format!("- {:<22} score {:>5.1}  {:<9} {}\n", i.name, i.score, i.verdict, i.detail);
    }
    let w = if r.warnings.is_empty() { "none".to_string() } else { r.warnings.join(", ") };
    s += &format!("Best: {} · {} · {} · warnings: {}\n", r.best, r.primary, r.secondary, w);
    s
}
