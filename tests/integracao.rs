
use ara1875::{analyze_str, demo_result, grafico_svg, PAGE};
#[test]
fn demo_has_five_segments_and_best() {
    let r = demo_result();
    assert_eq!(r.items.len(), 5);
    assert_ne!(r.best, "—");
    assert_eq!(r.primary, "76 km");
}
#[test]
fn late_departure_misses_tide_windows() {
    let early = analyze_str(r#"{"departure_hour":7,"segments":[{"name":"A","km":20,"viewpoint":90,"tide_safe_from":7,"tide_safe_until":12,"exposure":10,"parking":30}]}"#).unwrap();
    let late = analyze_str(r#"{"departure_hour":17,"segments":[{"name":"A","km":20,"viewpoint":90,"tide_safe_from":7,"tide_safe_until":12,"exposure":10,"parking":30}]}"#).unwrap();
    assert_eq!(early.items[0].verdict, "ok");
    assert_eq!(late.items[0].verdict, "tide");
    assert!(late.warnings.contains(&"tide_window".to_string()));
}
#[test]
fn exposed_cliff_warns() {
    let r = demo_result();
    assert!(r.warnings.contains(&"exposed_cliff".to_string()));
    assert!(r.warnings.contains(&"scarce_parking".to_string()));
}
#[test]
fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("<svg")); }
#[test]
fn empty_payload_safe() { assert_eq!(analyze_str("{}").unwrap().best, "—"); }
fn keys(code: &str) -> Vec<String> {
    let start = PAGE.find(&format!("{}:{{", code)).unwrap() + code.len() + 2;
    let block = &PAGE[start..PAGE[start..].find('}').unwrap() + start];
    let mut out = Vec::new();
    for part in block.split("\",") {
        if let Some((k, _)) = part.split_once(':') { out.push(k.trim().to_string()); }
    }
    out.sort(); out
}
#[test]
fn trilingual_keys_match() {
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("||\"en\""));
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(other), "{} -> {}", f, other);
        }
    }
}
