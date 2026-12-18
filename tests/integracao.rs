use ara1863::json::parse;
use ara1863::nucleo::{atlas, priority, surface_speed, DEMO_JSON};
use ara1863::web::{handle, PAGE};

#[test]
fn demo_atlas() {
    let r = atlas(&parse(DEMO_JSON).unwrap()).unwrap();
    assert_eq!(r.roads.len(), 6);
    assert_eq!(r.oldest_year, 1877);
    assert_eq!(r.total_sites, 148);
    assert_eq!(r.roads[0].name, "Old Salt Route");
    assert!(r.warnings.contains(&"warn_condition"));
    assert!(r.warnings.contains(&"warn_dirt"));
}

#[test]
fn priority_and_speed() {
    assert_eq!(surface_speed("paved").unwrap(), 55.0);
    assert!(surface_speed("ice").is_err());
    // density 9.2, condition 2, age 149 -> 18.4 + 12 + 1.49 = 31.9
    assert_eq!(priority(9.2, 2, 149), 31.9);
}

#[test]
fn errors() {
    assert!(atlas(&parse("{}").unwrap()).is_err());
    assert!(atlas(&parse(r#"{"roads":[]}"#).unwrap()).is_err());
    assert!(parse("{oops").is_err());
}

#[test]
fn api_handler() {
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"agente\":\"ara1863\""));
    assert!(body.contains("\"porta\":18630"));
    let (status, _, body) = handle("POST", "/api/roads", DEMO_JSON);
    assert_eq!(status, 200);
    assert!(body.contains("Royal Ridge Road"));
    let (status, _, _) = handle("POST", "/api/roads", "{}");
    assert_eq!(status, 400);
    let (status, _, _) = handle("GET", "/nope", "");
    assert_eq!(status, 404);
}

#[test]
fn trilingual_page_and_readmes() {
    for s in ["\"en\":{", "\"pt\":{", "\"es\":{", "data-lang=\"en\"", "data-lang=\"pt\"",
              "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(s), "page missing {s}");
    }
    // identical key sets in the three dictionaries
    let mut key_sets: Vec<Vec<String>> = Vec::new();
    for lang in ["en", "pt", "es"] {
        let start = PAGE.find(&format!("\"{lang}\":{{")).unwrap() + lang.len() + 4;
        let end = PAGE[start..].find('}').unwrap() + start;
        let keys: Vec<String> = PAGE[start..end].split("\",\"")
            .filter_map(|part| part.split("\":").next())
            .map(|k| k.trim_matches('"').to_string()).collect();
        key_sets.push(keys);
    }
    assert_eq!(key_sets[0], key_sets[1]);
    assert_eq!(key_sets[0], key_sets[2]);
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}

#[test]
fn grafico_file_exists() {
    let svg = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert!(svg.contains("preservation priority"));
    assert!(svg.contains("Royal Ridge Road"));
}
