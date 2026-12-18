use ara1799::catalogo::CATALOG;
use ara1799::grafico::grafico_svg;
use ara1799::nucleo::{
    agent_of_the_day, by_number, catalog_json, language_counts, neighbours, normalize, search,
};
use ara1799::web::{handle, health_json, PAGE};
use std::collections::{BTreeSet, HashSet};

#[test]
fn catalog_has_exactly_the_99_agents_of_family_17xx() {
    assert_eq!(CATALOG.len(), 99);
    let numbers: Vec<u32> = CATALOG.iter().map(|a| a.n).collect();
    assert_eq!(numbers, (1700..=1798).collect::<Vec<_>>());
    let unique: HashSet<u32> = numbers.iter().copied().collect();
    assert_eq!(unique.len(), 99);
    for a in CATALOG.iter() {
        assert_eq!(a.port, a.n * 10, "ara{} port", a.n);
        assert!(!a.name.is_empty() && !a.function.is_empty() && !a.ui.is_empty());
        assert!(a.palette.starts_with('#') && a.palette.len() == 7);
        // Language rotation of the family: n%4 → 0 Go, 1 TS, 2 Python, 3 Rust.
        let expected = match a.n % 4 {
            0 => "Go",
            1 => "TypeScript",
            2 => "Python",
            _ => "Rust",
        };
        assert_eq!(a.lang, expected, "ara{} language", a.n);
    }
    assert_eq!(CATALOG[0].name, "Estrategista · Futebol");
    assert_eq!(CATALOG[98].n, 1798);
    assert_eq!(CATALOG[98].name, "League Table Calculator");
    assert_eq!(by_number(1796).unwrap().name, "Season Calendar Planner");
    assert_eq!(by_number(1797).unwrap().lang, "TypeScript");
    assert!(by_number(1799).is_none(), "the hub does not catalog itself");
    assert!(by_number(1699).is_none());
}

#[test]
fn language_counts_cover_the_catalog() {
    let counts = language_counts();
    assert_eq!(counts.iter().map(|(_, c)| c).sum::<usize>(), 99);
    assert_eq!(
        counts,
        vec![("Go", 25), ("TypeScript", 25), ("Python", 25), ("Rust", 24)]
    );
}

#[test]
fn search_and_filters() {
    assert_eq!(search("", "").len(), 99);
    assert_eq!(search("", "Rust").len(), 24);
    assert_eq!(search("", "go").len(), 25);
    let by_num = search("1798", "");
    assert_eq!(by_num.len(), 1);
    assert_eq!(by_num[0].name, "League Table Calculator");
    assert!(search("tournament bracket", "").iter().any(|a| a.n == 1797));
    assert!(search("season calendar", "").iter().any(|a| a.n == 1796));
    // Accent-insensitive: the 1700 function is in Portuguese.
    assert!(search("estrategia", "").iter().any(|a| a.n == 1700));
    assert_eq!(normalize("Natação ÇÃ"), "natacao ca");
    assert!(search("zzzz-no-match", "").is_empty());
    // Combined text + language filter.
    assert!(search("league", "Python").iter().any(|a| a.n == 1798));
    assert!(search("league", "Rust").iter().all(|a| a.n != 1798));
}

#[test]
fn ring_neighbours_and_agent_of_the_day() {
    let (prev, next) = neighbours(1700).unwrap();
    assert_eq!(prev.n, 1798);
    assert_eq!(next.n, 1701);
    let (prev, next) = neighbours(1798).unwrap();
    assert_eq!(prev.n, 1797);
    assert_eq!(next.n, 1700);
    assert!(neighbours(1799).is_none());
    let day = agent_of_the_day();
    assert_eq!(day.n, CATALOG[352 % 99].n);
    assert_eq!(agent_of_the_day().n, day.n, "deterministic");
}

#[test]
fn catalog_json_shape() {
    let json = catalog_json(&CATALOG, "", "");
    assert!(json.contains("\"total\":99"));
    assert!(json.contains("\"count\":99"));
    assert!(json.contains("\"range\":[1700,1798]"));
    assert_eq!(json.matches("\"repo\":\"ara").count(), 99);
    let filtered = catalog_json(&search("", "Rust"), "", "Rust");
    assert!(filtered.contains("\"count\":24"));
    assert!(filtered.contains("\"total\":99"));
}

#[test]
fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1799\",\"porta\":17990}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"total\":99"));
    assert!(body.contains("\"agent_of_the_day\""));
    let (code, _, body) = handle("GET", "/api/catalog", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"count\":99"));
    let (code, _, body) = handle("GET", "/api/catalog?q=1797", "");
    assert_eq!(code, 200);
    assert!(body.contains("Tournament Bracket Builder"));
    let (code, _, body) = handle("GET", "/api/catalogo?lang=Python", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"count\":25"));
    let (code, _, body) = handle("POST", "/api/search", "{\"q\":\"league\",\"lang\":\"Python\"}");
    assert_eq!(code, 200);
    assert!(body.contains("League Table Calculator"));
    assert_eq!(handle("GET", "/nope", "").0, 404);
    let (code, _, body) = handle("GET", "/", "");
    assert_eq!(code, 200);
    assert!(body.contains("ARA 1799"));
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#facc15"));
    assert_eq!(grafico_svg().matches("<title>ara").count(), 99);
}

fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find("const I18N = ").unwrap();
    let seg = &PAGE[start..];
    let lstart = seg.find(&format!("\"{}\":", lang)).unwrap();
    let rest = &seg[lstart..];
    let end = [rest.find("},"), rest.find("};")].into_iter().flatten().min().unwrap_or(rest.len());
    let toks: Vec<&str> = rest[..end].split('"').collect();
    let mut keys = BTreeSet::new();
    for w in toks.windows(2) {
        if w[1].starts_with(':') {
            keys.insert(w[0].to_string());
        }
    }
    keys.remove(lang);
    keys
}

#[test]
fn trilingual_ui_and_readmes() {
    let (en, pt, es) = (i18n_keys("en"), i18n_keys("pt"), i18n_keys("es"));
    assert!(en.len() >= 20, "keys: {:?}", en);
    assert_eq!(en, pt);
    assert_eq!(en, es);
    for needle in [
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "localStorage.getItem(\"ara1799-lang\")||\"en\"",
        "localStorage.setItem(\"ara1799-lang\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f {
                assert!(txt.contains(other), "{} missing link to {}", f, other);
            }
        }
        assert!(txt.contains("127.0.0.1:17990"), "{}", f);
        assert!(txt.contains("assets/demo.gif"), "{}", f);
    }
}
