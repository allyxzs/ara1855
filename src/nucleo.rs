
use crate::json::{escape, num, parse, Value};

pub struct Resultado {
    pub summary: Vec<(String, f64)>,
    pub items: Vec<(String, f64, String)>,
    pub warnings: Vec<String>,
}

pub const DEMO_INPUT: &str = "{\"distance_km\": 42, \"truck_m3\": 18, \"helpers\": 3, \"items\": [{\"name\": \"Living room\", \"boxes\": 18, \"volume_m3\": 4.2, \"fragile\": false}, {\"name\": \"Kitchen\", \"boxes\": 14, \"volume_m3\": 2.6, \"fragile\": true}, {\"name\": \"Bedroom\", \"boxes\": 16, \"volume_m3\": 5.0, \"fragile\": false}, {\"name\": \"Office\", \"boxes\": 9, \"volume_m3\": 1.8, \"fragile\": true}, {\"name\": \"Bathroom\", \"boxes\": 6, \"volume_m3\": 0.9, \"fragile\": true}, {\"name\": \"Garage\", \"boxes\": 12, \"volume_m3\": 3.4, \"fragile\": false}]}";

pub fn demo() -> Resultado {
    plan(&parse(DEMO_INPUT).expect("demo input"))
}

pub fn resultado_json(r: &Resultado) -> String {
    let summary: Vec<String> = r.summary.iter()
        .map(|(k, v)| format!("\"{}\":{}", k, num(*v))).collect();
    let items: Vec<String> = r.items.iter()
        .map(|(name, value, detail)| format!(
            "{{\"name\":\"{}\",\"value\":{},\"detail\":\"{}\"}}",
            escape(name), num(*value), escape(detail))).collect();
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!("{{\"agent\":\"ara1855\",\"summary\":{{{}}},\"items\":[{}],\"warnings\":[{}]}}",
        summary.join(","), items.join(","), warnings.join(","))
}

pub fn demo_json() -> String {
    format!("{{\"input\":{},\"result\":{}}}", DEMO_INPUT, resultado_json(&demo()))
}

use crate::json::{pyfloat, r1, r2};

pub fn plan(input: &Value) -> Resultado {
    let items = input.items();
    let distance = input.f("distance_km", 42.0);
    let truck = input.f("truck_m3", 18.0).max(0.1);
    let helpers = input.f("helpers", 3.0).max(1.0);
    let boxes: f64 = items.iter().map(|i| i.f("boxes", 0.0)).sum();
    let volume: f64 = items.iter().map(|i| i.f("volume_m3", 0.0)).sum();
    let fragile: f64 = items.iter().filter(|i| i.b("fragile")).map(|i| i.f("boxes", 0.0)).sum();
    let trips = if volume > 0.0 { (volume / truck).ceil().max(1.0) } else { 0.0 };
    let crew_hours = volume * 0.35 + boxes * 0.04;
    let elapsed = crew_hours / helpers;
    let cost_low = trips * (180.0 + distance * 2.2) + helpers * elapsed * 35.0;
    let summary = vec![
        ("total_boxes".into(), boxes),
        ("total_volume_m3".into(), r2(volume)),
        ("trips".into(), trips),
        ("tape_rolls".into(), (boxes / 12.0).ceil()),
        ("bubble_wrap_m".into(), (fragile * 1.5).ceil()),
        ("loading_hours".into(), r1(elapsed)),
        ("cost_low".into(), cost_low.round()),
        ("cost_high".into(), (cost_low * 1.35).round()),
        ("start_weeks_before".into(), if boxes <= 40.0 { 2.0 } else if boxes <= 100.0 { 4.0 } else { 6.0 }),
        ("fragile_boxes".into(), fragile),
    ];
    let mut warnings = Vec::new();
    if boxes > 0.0 && fragile / boxes > 0.3 { warnings.push("fragile_share".into()); }
    if trips > 2.0 { warnings.push("many_trips".into()); }
    if trips == 1.0 && volume > 0.9 * truck { warnings.push("tight_truck".into()); }
    let rows = items.iter().map(|i| {
        let vol = i.f("volume_m3", 0.0);
        let pct = if volume > 0.0 { r1(vol / volume * 100.0) } else { 0.0 };
        (i.s("name"), r2(vol), format!("{} · {}%", num(i.f("boxes", 0.0)), pyfloat(pct)))
    }).collect();
    Resultado { summary, items: rows, warnings }
}
