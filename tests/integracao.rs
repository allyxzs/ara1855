
use ara1855::grafico::grafico_svg;
use ara1855::json::{parse, Value};
use ara1855::nucleo::{demo, resultado_json};
use ara1855::web::{health_json, PAGINA};

#[test]
fn demo_summary_matches_expected() {
    let r = demo();
    let v = r.summary.iter().find(|(k, _)| k == "total_boxes").unwrap().1;
    assert!((v - 75.0).abs() < 0.001, "{}", v);
    assert_eq!(r.items.len(), 6);
    assert!(resultado_json(&r).contains("\"agent\":\"ara1855\""));
}

#[test]
fn warnings_are_expected_codes() {
    let r = demo();
    let expected: Vec<&str> = vec!["fragile_share", "tight_truck"];
    assert_eq!(r.warnings, expected);
}

#[test]
fn health_and_chart() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1855\",\"porta\":18550}");
    let svg = grafico_svg();
    assert!(svg.starts_with("<svg") && svg.contains("ARA 1855"));
    assert_eq!(svg, grafico_svg(), "chart must be deterministic");
}

#[test]
fn page_is_trilingual_with_equal_keys() {
    assert!(PAGINA.contains("localStorage") && PAGINA.contains("data-lang=\"en\""));
    assert!(PAGINA.contains("data-lang=\"pt\"") && PAGINA.contains("data-lang=\"es\""));
    let start = PAGINA.find("/*I18N*/").unwrap() + 8;
    let end = PAGINA.find("/*ENDI18N*/").unwrap();
    let dict = parse(&PAGINA[start..end]).expect("i18n json");
    let keys = |lang: &str| -> Vec<String> {
        match dict.get(lang) {
            Some(Value::Obj(pairs)) => { let mut k: Vec<String> =
                pairs.iter().map(|(k, _)| k.clone()).collect(); k.sort(); k }
            _ => panic!("missing {}", lang),
        }
    };
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    assert!(keys("en").len() >= 20);
}

#[test]
fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{}", f);
        assert!(text.contains("assets/demo.gif"), "{}", f);
    }
}
