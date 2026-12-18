use ara2047::json::{parse, Value};
use ara2047::{analyze, band_of, demo_result, grafico_svg, handle, pagina_html, I18N_JSON, METRICS};

#[test]
fn demo_deterministic() {
    assert_eq!(demo_result(), demo_result());
    let count = demo_result().get("summary").and_then(|s| s.get("count")).and_then(Value::as_num);
    assert_eq!(count, Some(6.0));
}

#[test]
fn bands() {
    assert_eq!(band_of(80.0), "excellent");
    assert_eq!(band_of(65.0), "good");
    assert_eq!(band_of(50.0), "watch");
    assert_eq!(band_of(49.9), "critical");
}

#[test]
fn invalid_input_errors() {
    assert!(analyze(&parse("{\"items\":[]}").unwrap()).is_err());
    assert!(analyze(&parse("{\"items\":[{\"name\":\"x\"}]}").unwrap()).is_err());
    assert!(parse("not json").is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#fbbf24"));
}

#[test]
fn i18n_same_keys() {
    let dict = parse(I18N_JSON).unwrap();
    let keys = |lang: &str| match dict.get(lang) {
        Some(Value::Obj(m)) => m.keys().cloned().collect::<Vec<_>>(),
        _ => panic!("missing {lang}"),
    };
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    let html = pagina_html();
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
              "localStorage", "ara2047-lang", "<html lang=\"en\">"] {
        assert!(html.contains(s), "page missing {s}");
    }
}

#[test]
fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        assert!(std::path::Path::new(f).exists(), "missing {f}");
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
}

#[test]
fn api_handler() {
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"agente\":\"ara2047\"") && body.contains("\"porta\":20470"));
    let (status, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"count\":6"));
    let fields: Vec<String> = METRICS.iter().map(|(k, _, _)| format!("\"{k}\":70")).collect();
    let payload = format!("{{\"items\":[{{\"name\":\"T\",{}}}]}}", fields.join(","));
    let (status, _, _) = handle("POST", "/api/check", &payload);
    assert_eq!(status, 200);
    let (status, _, _) = handle("POST", "/api/check", "{}");
    assert_eq!(status, 400);
    let (status, _, _) = handle("GET", "/", "");
    assert_eq!(status, 200);
}
