//! main.rs — CLI of ARA 1799 Central Sport Hub.
//!   ara1799 demo [--lang en|pt|es]
//!   ara1799 catalog [busca.json] | search <terms...> [--lang Go]
//!   ara1799 grafico [out.svg]
//!   ara1799 serve
//!   ara1799 --version

use ara1799::catalogo::CATALOG;
use ara1799::grafico::grafico_svg;
use ara1799::nucleo::{agent_of_the_day, json_string_field, language_counts, search, REFERENCE_DATE};
use ara1799::web::serve;
use std::process::ExitCode;

fn print_agents(agents: &[ara1799::catalogo::Agent]) {
    for a in agents {
        println!(
            "ara{}  {:<34} {:<11} port {:<6} {}",
            a.n, a.name, a.lang, a.port, a.function
        );
    }
}

fn demo(lang: &str) {
    let (title, agents_word, day_word) = match lang {
        "pt" => ("Central do Esporte", "agentes", "agente da data de referência"),
        "es" => ("Central del Deporte", "agentes", "agente de la fecha de referencia"),
        _ => ("Central Sport Hub", "agents", "agent of the reference date"),
    };
    println!("ARA 1799 — {title} (demo, {REFERENCE_DATE})");
    println!(
        "family 17xx · {} {agents_word} · ara1700–ara1798 · hub ara1799 at 127.0.0.1:17990",
        CATALOG.len()
    );
    for (l, c) in language_counts() {
        println!("  {l:<11} {c} {agents_word}");
    }
    let day = agent_of_the_day();
    println!("{day_word}: ara{} {} ({}, port {})", day.n, day.name, day.lang, day.port);
    println!("first: ara{} {} · last: ara{} {}",
        CATALOG[0].n, CATALOG[0].name, CATALOG[98].n, CATALOG[98].name);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut filter_lang = String::new();
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() {
            // demo: UI language; search/catalog: language filter when it
            // names a programming language.
            match args[i + 1].as_str() {
                "en" | "pt" | "es" => lang = args[i + 1].clone(),
                other => filter_lang = other.to_string(),
            }
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    match rest.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => {
            println!("ara1799 1.0.0");
            ExitCode::SUCCESS
        }
        Some("demo") => {
            demo(&lang);
            ExitCode::SUCCESS
        }
        Some("catalog") | Some("catalogo") => {
            // Optional JSON file: {"q": "futebol", "lang": "Go"}
            let (mut q, mut l) = (String::new(), filter_lang.clone());
            if let Some(path) = rest.get(1) {
                match std::fs::read_to_string(path) {
                    Ok(text) => {
                        q = json_string_field(&text, "q")
                            .or_else(|| json_string_field(&text, "query"))
                            .unwrap_or_default();
                        if let Some(v) = json_string_field(&text, "lang") {
                            l = v;
                        }
                    }
                    Err(e) => {
                        eprintln!("cannot read {path}: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            let found = search(&q, &l);
            println!("{} of {} agents", found.len(), CATALOG.len());
            print_agents(&found);
            ExitCode::SUCCESS
        }
        Some("search") | Some("busca") => {
            let q = rest[1..].join(" ");
            let found = search(&q, &filter_lang);
            println!("{} of {} agents", found.len(), CATALOG.len());
            print_agents(&found);
            ExitCode::SUCCESS
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match rest.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => {
                        println!("wrote {path}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        ExitCode::FAILURE
                    }
                },
                None => {
                    print!("{svg}");
                    ExitCode::SUCCESS
                }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: ara1799 <demo [--lang en|pt|es]|catalog [busca.json]|search <terms> [--lang Go]|grafico [out.svg]|serve|--version>");
            ExitCode::FAILURE
        }
    }
}
