//! nucleo.rs — search, filtering and statistics over the 99-agent catalog.

use crate::catalogo::{Agent, CATALOG};

pub const FAMILY: &str = "17xx";
pub const FIRST: u32 = 1700;
pub const LAST: u32 = 1798;
pub const HUB: u32 = 1799;
pub const REFERENCE_DATE: &str = "2026-12-18";

/// Lowercase + strip common Latin accents so "natacao" finds "Natação".
pub fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Search by free text (number, name, function, UI metaphor) and language.
/// Empty query + empty language returns the whole catalog, in number order.
pub fn search(query: &str, lang: &str) -> Vec<Agent> {
    let q = normalize(query.trim());
    let l = normalize(lang.trim());
    CATALOG
        .iter()
        .copied()
        .filter(|a| l.is_empty() || normalize(a.lang) == l)
        .filter(|a| {
            q.is_empty()
                || q.split_whitespace().all(|term| {
                    a.n.to_string().contains(term)
                        || normalize(a.name).contains(term)
                        || normalize(a.function).contains(term)
                        || normalize(a.ui).contains(term)
                        || normalize(a.lang).contains(term)
                })
        })
        .collect()
}

pub fn by_number(n: u32) -> Option<Agent> {
    CATALOG.iter().copied().find(|a| a.n == n)
}

/// (language, count) pairs in rotation order Go, TypeScript, Python, Rust.
pub fn language_counts() -> Vec<(&'static str, usize)> {
    ["Go", "TypeScript", "Python", "Rust"]
        .iter()
        .map(|lang| (*lang, CATALOG.iter().filter(|a| a.lang == *lang).count()))
        .collect()
}

/// Deterministic "agent of the reference date" (2026-12-18 → day 352).
pub fn agent_of_the_day() -> Agent {
    CATALOG[352 % CATALOG.len()]
}

/// Neighbours in the family ring (previous, next), wrapping at the edges.
pub fn neighbours(n: u32) -> Option<(Agent, Agent)> {
    let i = CATALOG.iter().position(|a| a.n == n)?;
    let prev = CATALOG[(i + CATALOG.len() - 1) % CATALOG.len()];
    let next = CATALOG[(i + 1) % CATALOG.len()];
    Some((prev, next))
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn agent_json(a: &Agent) -> String {
    format!(
        "{{\"n\":{},\"name\":\"{}\",\"function\":\"{}\",\"lang\":\"{}\",\"port\":{},\"palette\":\"{}\",\"ui\":\"{}\",\"repo\":\"ara{}\",\"url\":\"http://127.0.0.1:{}\"}}",
        a.n,
        json_escape(a.name),
        json_escape(a.function),
        json_escape(a.lang),
        a.port,
        json_escape(a.palette),
        json_escape(a.ui),
        a.n,
        a.port
    )
}

pub fn catalog_json(agents: &[Agent], query: &str, lang: &str) -> String {
    let items: Vec<String> = agents.iter().map(agent_json).collect();
    let counts: Vec<String> = language_counts()
        .iter()
        .map(|(l, c)| format!("\"{}\":{}", l, c))
        .collect();
    format!(
        "{{\"hub\":\"ara1799\",\"family\":\"{}\",\"range\":[{},{}],\"total\":{},\"count\":{},\"query\":\"{}\",\"lang\":\"{}\",\"languages\":{{{}}},\"agents\":[{}]}}",
        FAMILY,
        FIRST,
        LAST,
        CATALOG.len(),
        agents.len(),
        json_escape(query),
        json_escape(lang),
        counts.join(","),
        items.join(",")
    )
}

pub fn demo_json() -> String {
    let day = agent_of_the_day();
    format!(
        "{{\"hub\":\"ara1799\",\"family\":\"{}\",\"reference\":\"{}\",\"total\":{},\"agent_of_the_day\":{},\"catalog\":{}}}",
        FAMILY,
        REFERENCE_DATE,
        CATALOG.len(),
        agent_json(&day),
        catalog_json(&CATALOG, "", "")
    )
}

/// Extract a string field from a flat JSON object body (stdlib-only parsing
/// for the two fields the API accepts: "q"/"query" and "lang").
pub fn json_string_field(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)?;
    let rest = &body[i + pat.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => return None,
            },
            c => out.push(c),
        }
    }
    None
}
