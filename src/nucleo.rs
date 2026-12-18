
use crate::json::{esc, Json};
#[derive(Clone, Debug)]
pub struct Item { pub name: String, pub score: f64, pub verdict: String, pub detail: String, pub metric: f64 }
#[derive(Clone, Debug)]
pub struct Result { pub best: String, pub primary: String, pub secondary: String,
    pub items: Vec<Item>, pub warnings: Vec<String> }
impl Result {
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.items.iter().map(|i| format!(
            "{{\"name\":\"{}\",\"score\":{},\"verdict\":\"{}\",\"detail\":\"{}\",\"metric\":{}}}",
            esc(&i.name), num(i.score), esc(&i.verdict), esc(&i.detail), num(i.metric))).collect();
        let warnings: Vec<String> = self.warnings.iter().map(|w| format!("\"{}\"", esc(w))).collect();
        format!("{{\"best\":\"{}\",\"primary\":\"{}\",\"secondary\":\"{}\",\"items\":[{}],\"warnings\":[{}]}}",
            esc(&self.best), esc(&self.primary), esc(&self.secondary), items.join(","), warnings.join(","))
    }
}
pub fn num(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 { format!("{}", x as i64) } else { format!("{:.2}", x) }
}
pub fn clamp(x: f64) -> f64 { x.max(0.0).min(100.0) }
pub fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }
pub fn sorted_warnings(mut w: Vec<String>) -> Vec<String> { w.sort(); w.dedup(); w }

/// Coastal planner: chained arrivals, tide windows, exposure, parking.
pub fn analyze(p: &Json) -> Result {
    let departure = p.f("departure_hour", 9.0);
    let mut clock = departure;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    let mut total_km = 0.0;
    let mut best = "—".to_string();
    let mut best_score = -1.0;
    for seg in p.arr("segments") {
        let km = seg.f("km", 0.0);
        total_km += km;
        clock += km / 42.0; // coastal average speed
        let viewpoint = seg.f("viewpoint", 0.0);
        let from = seg.f("tide_safe_from", 0.0);
        let until = seg.f("tide_safe_until", 24.0);
        let exposure = seg.f("exposure", 0.0);
        let parking = seg.f("parking", 0.0);
        let tide_ok = clock >= from && clock <= until;
        let score = round1(clamp(viewpoint * 0.6 + if tide_ok { 25.0 } else { 0.0 }
            + parking.min(50.0) * 0.2 - exposure * 0.15));
        let verdict = if !tide_ok { "tide" } else if exposure >= 75.0 { "wind" } else { "ok" };
        if !tide_ok { warnings.push("tide_window".to_string()); }
        if exposure >= 75.0 { warnings.push("exposed_cliff".to_string()); }
        if viewpoint >= 90.0 && parking < 15.0 { warnings.push("scarce_parking".to_string()); }
        if score > best_score { best_score = score; best = seg.s("name"); }
        let hh = clock.floor() as i64;
        let mm = ((clock - hh as f64) * 60.0).round() as i64;
        items.push(Item { name: seg.s("name"), score, verdict: verdict.to_string(), metric: viewpoint,
            detail: format!("{:.0} km · arrive {:02}:{:02} · tide {:02.0}–{:02.0}h · viewpoint {:.0} · {} parking",
                km, hh % 24, mm % 60, from, until, viewpoint, parking as i64) });
        if viewpoint >= 85.0 { clock += 20.0 / 60.0; } // photo stop
    }
    let drive = clock - departure;
    Result { best, primary: format!("{:.0} km", total_km),
        secondary: format!("{:.1} h", drive), items, warnings: sorted_warnings(warnings) }
}
