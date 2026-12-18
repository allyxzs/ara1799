//! web.rs — stadium-ring page + JSON API (handle is pure and testable).

pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1799 — Central Sport Hub</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 520px at 50% -12%,#4a3a08 0,transparent 62%),radial-gradient(800px 480px at 95% 10%,#0d2b3a 0,transparent 55%),#100d03;color:#f7f0d8}
.wrap{max-width:1320px;margin:0 auto;padding:26px 20px 40px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:16px;align-items:center;min-width:0}
.logo{width:68px;height:68px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#fde68a,#facc15 55%,#a16207);display:grid;place-items:center;font-weight:800;font-size:19px;color:#2a1f02;box-shadow:0 10px 34px rgba(250,204,21,.4)}
h1{margin:0;font-size:clamp(24px,4vw,38px);letter-spacing:-.02em}
.slogan{color:#cfc29a;margin-top:4px}
.langs{display:flex;gap:8px;flex-wrap:wrap}
.langs button{border:1px solid #6b5a1e;background:rgba(255,255,255,.05);color:#f0e6c8;border-radius:999px;padding:9px 16px;font-weight:700;cursor:pointer}
.langs button.on{background:#facc15;color:#2a1f02;border-color:#facc15}
.pills{display:flex;flex-wrap:wrap;gap:10px;margin:20px 0}
.pill{background:rgba(255,255,255,.06);border:1px solid rgba(250,204,21,.45);border-radius:999px;padding:10px 18px;font-weight:700}
.pill b{color:#facc15}
.grid{display:grid;grid-template-columns:minmax(320px,1fr) minmax(320px,1.35fr);gap:18px;align-items:start}
@media(max-width:920px){.grid{grid-template-columns:1fr}}
.card{background:linear-gradient(160deg,rgba(255,255,255,.07),rgba(255,255,255,.02));border:1px solid rgba(250,204,21,.3);border-radius:24px;padding:20px;backdrop-filter:blur(8px)}
.card h2{margin:0 0 14px;font-size:13px;letter-spacing:.16em;color:#facc15}
input[type=search]{width:100%;background:rgba(0,0,0,.4);border:1px solid #6b5a1e;color:#f7f0d8;border-radius:999px;padding:13px 20px;font:inherit}
.filters{display:flex;flex-wrap:wrap;gap:8px;margin:14px 0}
.filters button{border:1px solid #6b5a1e;background:transparent;color:#f0e6c8;border-radius:999px;padding:8px 15px;font-weight:700;cursor:pointer}
.filters button.on{background:#facc15;color:#2a1f02}
.cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(225px,1fr));gap:12px;max-height:640px;overflow-y:auto;padding-right:4px}
.agent{background:rgba(0,0,0,.32);border:1px solid rgba(250,204,21,.22);border-radius:18px;padding:14px;cursor:pointer;text-align:left;color:inherit;font:inherit;width:100%}
.agent:hover{border-color:#facc15}
.agent .num{font-weight:800;font-size:20px}
.agent .name{font-weight:700;margin:3px 0}
.agent .fn{color:#cfc29a;font-size:13px;line-height:1.4}
.agent .meta{display:flex;flex-wrap:wrap;gap:6px;margin-top:10px}
.tag{border-radius:999px;padding:2px 10px;font-size:12px;font-weight:800;color:#141003}
.tag.ghost{background:transparent;border:1px solid #6b5a1e;color:#cfc29a}
.dot{cursor:pointer}
.detail .big{font-size:34px;font-weight:800}
.detail a{color:#facc15;font-weight:700}
.kv{display:flex;flex-wrap:wrap;gap:8px 18px;margin-top:12px;color:#cfc29a}
.kv b{color:#f7f0d8}
footer{color:#a99a6b;margin-top:22px;font-size:13px}
</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand"><div class="logo">1799</div>
    <div><h1 data-i18n="title"></h1><div class="slogan" data-i18n="slogan"></div></div>
  </div>
  <nav class="langs" aria-label="Language">
    <button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
  </nav>
</header>
<div class="pills" id="pills"></div>
<div class="grid">
  <div>
    <section class="card"><h2 data-i18n="ring"></h2><div id="ring"></div></section>
    <section class="card detail" style="margin-top:18px"><h2 data-i18n="detail"></h2><div id="detail"></div></section>
  </div>
  <section class="card">
    <input type="search" id="q">
    <div class="filters" id="filters"></div>
    <p id="count" style="color:#cfc29a"></p>
    <div class="cards" id="cards"></div>
  </section>
</div>
<footer data-i18n="footer"></footer>
</div>
<script>
const I18N = {"en": {"title": "Central Sport Hub", "slogan": "Catalog, search and entry point for the 99 agents of family 17xx", "ring": "STADIUM HUB RING", "search": "Search by number, name, function or UI…", "all": "All languages", "agents": "agents", "showing": "showing", "of": "of", "port": "port", "open": "open local agent", "detail": "Agent detail", "function": "Function", "language": "Language", "ui": "Interface", "palette": "Palette", "neighbours": "Neighbours in the ring", "day": "Agent of the reference date", "noresults": "No agent matches that search — try a number (1700–1798), a sport or a language.", "footer": "Local and private · 127.0.0.1:17990 · zero dependencies · catalog embedded from plan-17xx", "family": "Family 17xx · Sport, Game & Movement"}, "pt": {"title": "Central do Esporte", "slogan": "Catálogo, busca e ponto de entrada dos 99 agentes da família 17xx", "ring": "ANEL DO ESTÁDIO CENTRAL", "search": "Busque por número, nome, função ou interface…", "all": "Todas as linguagens", "agents": "agentes", "showing": "mostrando", "of": "de", "port": "porta", "open": "abrir agente local", "detail": "Detalhe do agente", "function": "Função", "language": "Linguagem", "ui": "Interface", "palette": "Paleta", "neighbours": "Vizinhos no anel", "day": "Agente da data de referência", "noresults": "Nenhum agente combina com essa busca — tente um número (1700–1798), um esporte ou uma linguagem.", "footer": "Local e privado · 127.0.0.1:17990 · zero dependências · catálogo embutido do plan-17xx", "family": "Família 17xx · Esporte, Jogo & Movimento"}, "es": {"title": "Central del Deporte", "slogan": "Catálogo, búsqueda y punto de entrada de los 99 agentes de la familia 17xx", "ring": "ANILLO DEL ESTADIO CENTRAL", "search": "Busca por número, nombre, función o interfaz…", "all": "Todos los lenguajes", "agents": "agentes", "showing": "mostrando", "of": "de", "port": "puerto", "open": "abrir agente local", "detail": "Detalle del agente", "function": "Función", "language": "Lenguaje", "ui": "Interfaz", "palette": "Paleta", "neighbours": "Vecinos en el anillo", "day": "Agente de la fecha de referencia", "noresults": "Ningún agente coincide con esa búsqueda: prueba un número (1700–1798), un deporte o un lenguaje.", "footer": "Local y privado · 127.0.0.1:17990 · cero dependencias · catálogo incrustado del plan-17xx", "family": "Familia 17xx · Deporte, Juego y Movimiento"}};
const LANG_COLORS={Go:"#38bdf8",TypeScript:"#a78bfa",Python:"#4ade80",Rust:"#fb923c"};
let lang=localStorage.getItem("ara1799-lang")||"en";
let catalog=[],selected=null,filterLang="";
function t(k){return I18N[lang][k]||k}
function ring(){
  const cx=300,cy=300,R=262;let s='<svg viewBox="0 0 600 600" width="100%" role="img">';
  [R,R*0.78,R*0.56].forEach(function(rr){s+='<circle cx="'+cx+'" cy="'+cy+'" r="'+rr+'" fill="none" stroke="rgba(250,204,21,.25)" stroke-width="2"/>'});
  catalog.forEach(function(a,i){
    const ang=-Math.PI/2+i*2*Math.PI/catalog.length;
    const rr=i%3===0?R:(i%3===1?R*0.78:R*0.56);
    const x=(cx+Math.cos(ang)*rr).toFixed(1),y=(cy+Math.sin(ang)*rr).toFixed(1);
    const sel=selected&&selected.n===a.n;
    s+='<circle class="dot" data-n="'+a.n+'" cx="'+x+'" cy="'+y+'" r="'+(sel?11:7)+'" fill="'+a.palette+'" stroke="'+(sel?"#fff":"rgba(0,0,0,.4)")+'" stroke-width="2"><title>ara'+a.n+" "+a.name+"</title></circle>";
  });
  s+='<text x="'+cx+'" y="'+(cy-2)+'" text-anchor="middle" fill="#facc15" font-size="72" font-weight="800">99</text>';
  s+='<text x="'+cx+'" y="'+(cy+34)+'" text-anchor="middle" fill="#cfc29a" font-size="18">'+t("agents")+" · 1700–1798</text></svg>";
  document.getElementById("ring").innerHTML=s;
  document.querySelectorAll(".dot").forEach(function(d){d.addEventListener("click",function(){select(parseInt(d.dataset.n,10))})});
}
function detail(){
  const el=document.getElementById("detail");
  if(!selected){el.innerHTML="—";return}
  const a=selected;
  const idx=catalog.findIndex(function(x){return x.n===a.n});
  const prev=catalog[(idx+catalog.length-1)%catalog.length],next=catalog[(idx+1)%catalog.length];
  el.innerHTML='<div class="big">ara'+a.n+" · "+a.name+"</div>"+
    "<p>"+a.function+"</p>"+
    '<div class="kv"><span>'+t("language")+": <b>"+a.lang+"</b></span>"+
    "<span>"+t("port")+": <b>"+a.port+"</b></span>"+
    "<span>"+t("ui")+": <b>"+a.ui+"</b></span>"+
    "<span>"+t("palette")+': <b style="color:'+a.palette+'">'+a.palette+"</b></span></div>"+
    '<p><a href="'+a.url+'" target="_blank" rel="noopener">'+t("open")+" → "+a.url+"</a></p>"+
    '<p style="color:#cfc29a">'+t("neighbours")+": ← ara"+prev.n+" "+prev.name+" · ara"+next.n+" "+next.name+" →</p>";
}
function select(n){selected=catalog.find(function(a){return a.n===n})||null;ring();detail();renderCards()}
function visible(){
  const q=document.getElementById("q").value.trim().toLowerCase();
  return catalog.filter(function(a){
    if(filterLang&&a.lang!==filterLang)return false;
    if(!q)return true;
    return q.split(/\s+/).every(function(term){
      return String(a.n).includes(term)||a.name.toLowerCase().includes(term)||
        a.function.toLowerCase().includes(term)||a.ui.toLowerCase().includes(term)||
        a.lang.toLowerCase().includes(term)});
  });
}
function renderCards(){
  const list=visible();
  document.getElementById("count").textContent=t("showing")+" "+list.length+" "+t("of")+" "+catalog.length+" "+t("agents");
  document.getElementById("cards").innerHTML=list.length?list.map(function(a){
    return '<button class="agent" data-n="'+a.n+'" style="border-top:4px solid '+a.palette+'">'+
      '<div class="num">ara'+a.n+'</div><div class="name">'+a.name+'</div><div class="fn">'+a.function+"</div>"+
      '<div class="meta"><span class="tag" style="background:'+LANG_COLORS[a.lang]+'">'+a.lang+"</span>"+
      '<span class="tag ghost">'+t("port")+" "+a.port+"</span>"+
      '<span class="tag ghost">'+a.ui+"</span></div></button>"}).join(""):
    "<p>"+t("noresults")+"</p>";
  document.querySelectorAll(".agent").forEach(function(b){b.addEventListener("click",function(){select(parseInt(b.dataset.n,10))})});
}
function renderFilters(counts){
  const langs=["","Go","TypeScript","Python","Rust"];
  document.getElementById("filters").innerHTML=langs.map(function(l){
    const label=l===""?t("all"):l+" ("+(counts[l]||0)+")";
    return '<button data-l="'+l+'" class="'+(filterLang===l?"on":"")+'">'+label+"</button>"}).join("");
  document.querySelectorAll("#filters button").forEach(function(b){
    b.addEventListener("click",function(){filterLang=b.dataset.l;renderFilters(counts);renderCards()})});
}
function applyLang(l){
  lang=l;localStorage.setItem("ara1799-lang",l);document.documentElement.lang=l==="pt"?"pt-BR":l;
  document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.dataset.i18n)});
  document.querySelectorAll(".langs button").forEach(function(b){b.classList.toggle("on",b.dataset.lang===l)});
  document.getElementById("q").placeholder=t("search");
  ring();detail();renderCards();
  if(window.__counts)renderFilters(window.__counts);
}
document.querySelectorAll(".langs button").forEach(function(b){b.addEventListener("click",function(){applyLang(b.dataset.lang)})});
document.getElementById("q").addEventListener("input",renderCards);
fetch("/api/demo").then(function(x){return x.json()}).then(function(d){
  catalog=d.catalog.agents;window.__counts=d.catalog.languages;
  selected=d.agent_of_the_day;
  document.getElementById("pills").innerHTML=
    '<span class="pill">'+t("family")+"</span>"+
    '<span class="pill"><b>99</b> '+t("agents")+" · ara1700–ara1798</span>"+
    '<span class="pill">'+t("day")+": <b>ara"+d.agent_of_the_day.n+" "+d.agent_of_the_day.name+"</b></span>";
  applyLang(lang);
});
applyLang(lang);
</script>
</body>
</html>
"####;

use crate::catalogo::CATALOG;
use crate::nucleo::{catalog_json, demo_json, json_string_field, search};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u32 = 17990;

pub fn health_json() -> String {
    "{\"ok\":true,\"agente\":\"ara1799\",\"porta\":17990}".to_string()
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => out.push(v),
                    Err(_) => out.push(bytes[i]),
                }
                i += 2;
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_param(path: &str, key: &str) -> String {
    let Some(qs) = path.split('?').nth(1) else { return String::new() };
    for pair in qs.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return url_decode(v);
            }
        }
    }
    String::new()
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    let route = path.split('?').next().unwrap_or(path);
    match (method, route) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("GET", "/api/catalog") | ("GET", "/api/catalogo") => {
            let q = query_param(path, "q");
            let lang = query_param(path, "lang");
            let found = search(&q, &lang);
            (200, "application/json", catalog_json(&found, &q, &lang))
        }
        ("POST", "/api/search") | ("POST", "/api/busca") => {
            let q = json_string_field(body, "q")
                .or_else(|| json_string_field(body, "query"))
                .unwrap_or_default();
            let lang = json_string_field(body, "lang").unwrap_or_default();
            let found = search(&q, &lang);
            (200, "application/json", catalog_json(&found, &q, &lang))
        }
        ("GET", "/api/agents") => (
            200,
            "application/json",
            catalog_json(&CATALOG, "", ""),
        ),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17990")?;
    println!("ARA 1799 Central Sport Hub at http://127.0.0.1:17990");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!(
                    "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code,
                    ctype,
                    payload.len(),
                    payload
                );
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
