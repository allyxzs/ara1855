
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json::parse;
use crate::nucleo::{demo_json, plan, resultado_json};

pub const PORTA: u16 = 18550;
pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1855 — Moving House Planner</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;color:#f2f4f8;
background:radial-gradient(900px 500px at 85% -10%,#d6c48f33,transparent 60%),radial-gradient(700px 420px at -10% 110%,#f59e0b2b,transparent 60%),#0b0e14;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,4.6vw,46px);margin:2px 0 6px;letter-spacing:-.02em}
h1 .num{color:#d6c48f} .slogan{color:#c6cdd9;max-width:640px;margin:0;font-size:17px}
.pill{display:inline-block;padding:5px 12px;border:1px solid #d6c48f88;border-radius:999px;color:#d6c48f;font-size:13px;font-weight:650}
.langbar{display:flex;gap:6px;flex-wrap:wrap} .langbar button{background:rgba(255,255,255,.06);color:#e8ecf3;border:1px solid rgba(255,255,255,.18);
padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700} .langbar button.on{background:#d6c48f;color:#11131a;border-color:#d6c48f}
.grid{display:grid;gap:18px;margin-top:20px}
body.layout-a .grid{grid-template-columns:1.05fr .95fr} body.layout-b .grid{grid-template-columns:1fr 1fr}
body.layout-b .hero-card{grid-column:1/-1} body.layout-c .grid{grid-template-columns:.95fr 1.05fr}
body.layout-c .hero-card{grid-column:1/-1;order:3} body.layout-d .wrap{max-width:980px}
body.layout-d .grid{grid-template-columns:1fr} body.layout-e .grid{grid-template-columns:.95fr 1.05fr}
body.layout-e .hero-card{order:2}
@media(max-width:820px){.grid{grid-template-columns:1fr!important}}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.12);border-radius:22px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.card h2{margin:0 0 12px;font-size:19px} .hero-art{width:100%;height:auto;display:block}
.node{cursor:pointer;transition:opacity .2s} .node:hover,.node.active{filter:brightness(1.35)}
.hint{color:#9aa6b8;font-size:14px;margin:8px 0 0} .sel{color:#d6c48f;font-weight:700}
.fields{display:flex;flex-wrap:wrap;gap:12px} .field{flex:1 1 150px;display:flex;flex-direction:column;gap:6px;font-size:14px;color:#c6cdd9}
input,textarea{background:rgba(0,0,0,.35);border:1px solid rgba(255,255,255,.16);border-radius:12px;color:#fff;padding:10px 12px;font:inherit}
textarea{width:100%;min-height:190px;font-family:ui-monospace,monospace;font-size:13px;margin-top:12px}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:14px}
button.act{background:linear-gradient(135deg,#d6c48f,#f59e0b);color:#11131a;border:0;padding:12px 22px;border-radius:999px;font-weight:800;cursor:pointer;font-size:15px}
button.ghost{background:rgba(255,255,255,.07);color:#eef1f6;border:1px solid rgba(255,255,255,.2);padding:12px 20px;border-radius:999px;font-weight:700;cursor:pointer}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.metric{background:rgba(0,0,0,.28);border:1px solid rgba(255,255,255,.1);border-radius:16px;padding:14px}
.metric b{display:block;font-size:30px;color:#d6c48f;letter-spacing:-.02em} .metric span{color:#b9c2d1;font-size:13px}
.bar-row{display:grid;grid-template-columns:minmax(110px,1.2fr) 2fr auto;gap:10px;align-items:center;margin:9px 0;font-size:14px}
.bar{height:14px;background:rgba(255,255,255,.09);border-radius:999px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#d6c48f,#f59e0b);border-radius:999px}
.warn{border-left:4px solid #f59e0b;background:rgba(255,255,255,.05);padding:10px 14px;border-radius:0 12px 12px 0;margin:9px 0}
.ok{color:#8ee6a8} footer{color:#8b96a9;font-size:13px;margin-top:22px;display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between}
</style></head>
<body class="layout-a"><div class="wrap">
<header><div><span class="pill">ARA 1855 · 127.0.0.1:18550</span>
<h1><span class="num">1855</span> <span data-i18n="title"></span></h1>
<p class="slogan" data-i18n="slogan"></p></div>
<nav class="langbar" aria-label="EN PT ES">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card hero-card"><svg class="hero-art" viewBox="0 0 430 260" role="img" aria-label="Moving House Planner"><g class="node" data-name="Kitchen"><rect x="30" y="150" width="120" height="80" rx="8" fill="rgba(245,158,11,.14)" stroke="#d6c48f" stroke-width="2"/><line x1="90.0" y1="150" x2="90.0" y2="230" stroke="#f59e0b" stroke-width="2" stroke-dasharray="5 4"/><text x="90.0" y="195.0" text-anchor="middle" fill="#f5efe0" font-size="14">Kitchen</text></g><g class="node" data-name="Bedroom"><rect x="160" y="150" width="110" height="80" rx="8" fill="rgba(214,196,143,.16)" stroke="#d6c48f" stroke-width="2"/><line x1="215.0" y1="150" x2="215.0" y2="230" stroke="#f59e0b" stroke-width="2" stroke-dasharray="5 4"/><text x="215.0" y="195.0" text-anchor="middle" fill="#f5efe0" font-size="14">Bedroom</text></g><g class="node" data-name="Garage"><rect x="280" y="150" width="100" height="80" rx="8" fill="rgba(245,158,11,.14)" stroke="#d6c48f" stroke-width="2"/><line x1="330.0" y1="150" x2="330.0" y2="230" stroke="#f59e0b" stroke-width="2" stroke-dasharray="5 4"/><text x="330.0" y="195.0" text-anchor="middle" fill="#f5efe0" font-size="14">Garage</text></g><g class="node" data-name="Living room"><rect x="70" y="75" width="110" height="70" rx="8" fill="rgba(214,196,143,.16)" stroke="#d6c48f" stroke-width="2"/><line x1="125.0" y1="75" x2="125.0" y2="145" stroke="#f59e0b" stroke-width="2" stroke-dasharray="5 4"/><text x="125.0" y="115.0" text-anchor="middle" fill="#f5efe0" font-size="14">Living room</text></g><g class="node" data-name="Office"><rect x="190" y="75" width="100" height="70" rx="8" fill="rgba(245,158,11,.14)" stroke="#d6c48f" stroke-width="2"/><line x1="240.0" y1="75" x2="240.0" y2="145" stroke="#f59e0b" stroke-width="2" stroke-dasharray="5 4"/><text x="240.0" y="115.0" text-anchor="middle" fill="#f5efe0" font-size="14">Office</text></g><g class="node" data-name="Bathroom"><rect x="130" y="15" width="90" height="55" rx="8" fill="rgba(214,196,143,.16)" stroke="#d6c48f" stroke-width="2"/><line x1="175.0" y1="15" x2="175.0" y2="70" stroke="#f59e0b" stroke-width="2" stroke-dasharray="5 4"/><text x="175.0" y="47.5" text-anchor="middle" fill="#f5efe0" font-size="14">Bathroom</text></g><rect x="20" y="232" width="380" height="8" rx="4" fill="#f59e0b"/></svg>
<p class="hint"><span data-i18n="hero_hint"></span> <span class="sel" id="sel"></span></p>
<p class="hint" data-i18n="desc"></p></section>
<section class="card"><h2 data-i18n="params"></h2><div class="fields"><label class="field"><span data-i18n="p_distance_km"></span><input type="number" step="any" data-param="distance_km" value="42"></label><label class="field"><span data-i18n="p_truck_m3"></span><input type="number" step="any" data-param="truck_m3" value="18"></label><label class="field"><span data-i18n="p_helpers"></span><input type="number" step="any" data-param="helpers" value="3"></label></div>
<label class="hint" data-i18n="items"></label>
<textarea id="items" spellcheck="false">[
 {
  "name": "Living room",
  "boxes": 18,
  "volume_m3": 4.2,
  "fragile": false
 },
 {
  "name": "Kitchen",
  "boxes": 14,
  "volume_m3": 2.6,
  "fragile": true
 },
 {
  "name": "Bedroom",
  "boxes": 16,
  "volume_m3": 5.0,
  "fragile": false
 },
 {
  "name": "Office",
  "boxes": 9,
  "volume_m3": 1.8,
  "fragile": true
 },
 {
  "name": "Bathroom",
  "boxes": 6,
  "volume_m3": 0.9,
  "fragile": true
 },
 {
  "name": "Garage",
  "boxes": 12,
  "volume_m3": 3.4,
  "fragile": false
 }
]</textarea>
<div class="btns"><button class="act" id="run" data-i18n="run"></button>
<button class="ghost" id="demo" data-i18n="demo"></button></div>
<p class="hint" id="err"></p></section>
<section class="card"><h2 data-i18n="summary"></h2><div class="metrics" id="metrics"></div>
<h2 style="margin-top:20px" data-i18n="breakdown"></h2><div id="bars"></div></section>
<section class="card"><h2 data-i18n="warnings"></h2><div id="warns"></div></section>
</div>
<footer><span data-i18n="local"></span><span>ARA 1855 · Rust · MIT</span></footer>
</div>
<script>
const I18N = /*I18N*/{"en": {"run": "Run plan", "demo": "Load demo", "items": "Items (JSON list)", "params": "Parameters", "results": "Results", "breakdown": "Breakdown", "warnings": "Warnings", "no_warnings": "No warnings for this plan.", "local": "Local only · 127.0.0.1 · no account, no cloud, no telemetry", "hero_hint": "Tap a highlighted element to inspect it.", "selected": "Selected", "invalid": "Invalid JSON in the items box.", "summary": "Summary", "lang": "Language", "title": "Moving House Planner", "slogan": "Boxes, volume, trips and a calm timeline for moving day — on your machine only.", "desc": "Enter each room with its boxes and volume; the planner totals the load, sizes the truck trips, estimates tape and bubble wrap, loading time and a cost range, and tells you how many weeks ahead to start packing.", "p_distance_km": "Distance (km)", "p_truck_m3": "Truck capacity (m³)", "p_helpers": "Helpers", "m_total_boxes": "Total boxes", "m_total_volume_m3": "Total volume (m³)", "m_trips": "Truck trips", "m_tape_rolls": "Tape rolls", "m_bubble_wrap_m": "Bubble wrap (m)", "m_loading_hours": "Loading hours", "m_cost_low": "Cost estimate (low)", "m_cost_high": "Cost estimate (high)", "m_start_weeks_before": "Start packing (weeks before)", "m_fragile_boxes": "Fragile boxes", "w_fragile_share": "More than 30% of boxes are fragile — pack them last, load them on top.", "w_many_trips": "More than two truck trips — a bigger truck may be cheaper.", "w_tight_truck": "The load nearly fills the truck — leave margin for furniture shapes."}, "pt": {"run": "Calcular plano", "demo": "Carregar demo", "items": "Itens (lista JSON)", "params": "Parâmetros", "results": "Resultados", "breakdown": "Detalhamento", "warnings": "Alertas", "no_warnings": "Nenhum alerta neste plano.", "local": "Somente local · 127.0.0.1 · sem conta, sem nuvem, sem telemetria", "hero_hint": "Toque num elemento destacado para inspecionar.", "selected": "Selecionado", "invalid": "JSON inválido na caixa de itens.", "summary": "Resumo", "lang": "Idioma", "title": "Planejador de Mudança", "slogan": "Caixas, volume, viagens e um cronograma calmo para o dia da mudança — só na sua máquina.", "desc": "Informe cada cômodo com suas caixas e volume; o planejador soma a carga, dimensiona as viagens do caminhão, estima fita e plástico-bolha, tempo de carga e faixa de custo, e diz com quantas semanas de antecedência começar a empacotar.", "p_distance_km": "Distância (km)", "p_truck_m3": "Capacidade do caminhão (m³)", "p_helpers": "Ajudantes", "m_total_boxes": "Caixas no total", "m_total_volume_m3": "Volume total (m³)", "m_trips": "Viagens do caminhão", "m_tape_rolls": "Rolos de fita", "m_bubble_wrap_m": "Plástico-bolha (m)", "m_loading_hours": "Horas de carga", "m_cost_low": "Custo estimado (baixo)", "m_cost_high": "Custo estimado (alto)", "m_start_weeks_before": "Comece a empacotar (semanas antes)", "m_fragile_boxes": "Caixas frágeis", "w_fragile_share": "Mais de 30% das caixas são frágeis — empacote por último e carregue por cima.", "w_many_trips": "Mais de duas viagens — um caminhão maior pode sair mais barato.", "w_tight_truck": "A carga quase enche o caminhão — deixe margem para o formato dos móveis."}, "es": {"run": "Calcular plan", "demo": "Cargar demo", "items": "Elementos (lista JSON)", "params": "Parámetros", "results": "Resultados", "breakdown": "Desglose", "warnings": "Avisos", "no_warnings": "Sin avisos en este plan.", "local": "Solo local · 127.0.0.1 · sin cuenta, sin nube, sin telemetría", "hero_hint": "Toca un elemento destacado para inspeccionarlo.", "selected": "Seleccionado", "invalid": "JSON no válido en la caja de elementos.", "summary": "Resumen", "lang": "Idioma", "title": "Planificador de Mudanza", "slogan": "Cajas, volumen, viajes y un cronograma tranquilo para el día de la mudanza — solo en tu máquina.", "desc": "Ingresa cada habitación con sus cajas y volumen; el planificador suma la carga, dimensiona los viajes del camión, estima cinta y plástico de burbujas, tiempo de carga y rango de costo, y dice con cuántas semanas de antelación empezar a empacar.", "p_distance_km": "Distancia (km)", "p_truck_m3": "Capacidad del camión (m³)", "p_helpers": "Ayudantes", "m_total_boxes": "Cajas en total", "m_total_volume_m3": "Volumen total (m³)", "m_trips": "Viajes del camión", "m_tape_rolls": "Rollos de cinta", "m_bubble_wrap_m": "Plástico de burbujas (m)", "m_loading_hours": "Horas de carga", "m_cost_low": "Costo estimado (bajo)", "m_cost_high": "Costo estimado (alto)", "m_start_weeks_before": "Empieza a empacar (semanas antes)", "m_fragile_boxes": "Cajas frágiles", "w_fragile_share": "Más del 30% de las cajas son frágiles — empácalas al final y cárgalas encima.", "w_many_trips": "Más de dos viajes — un camión más grande puede salir más barato.", "w_tight_truck": "La carga casi llena el camión — deja margen para la forma de los muebles."}}/*ENDI18N*/;
const KEY="ara1855-lang"; let lang=localStorage.getItem(KEY)||"en"; if(!I18N[lang]) lang="en";
let last=null;
function t(k){return I18N[lang][k]||k}
function applyLang(l){lang=l;localStorage.setItem(KEY,l);document.documentElement.lang=(l==="pt"?"pt-BR":l);
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=t(e.dataset.i18n));
 document.querySelectorAll(".langbar button").forEach(b=>b.classList.toggle("on",b.dataset.lang===l));
 if(last) render(last);}
document.querySelectorAll(".langbar button").forEach(b=>b.onclick=()=>applyLang(b.dataset.lang));
document.querySelectorAll(".node").forEach(n=>n.addEventListener("click",()=>{
 document.querySelectorAll(".node").forEach(x=>x.classList.remove("active"));n.classList.add("active");
 document.getElementById("sel").textContent=t("selected")+": "+n.dataset.name;}));
function render(r){last=r;
 document.getElementById("metrics").innerHTML=Object.entries(r.summary).map(([k,v])=>
  '<div class="metric"><b>'+v+'</b><span>'+t("m_"+k)+'</span></div>').join("");
 const max=Math.max(1,...r.items.map(i=>Math.abs(i.value)));
 document.getElementById("bars").innerHTML=r.items.map(i=>
  '<div class="bar-row"><span>'+i.name+'</span><div class="bar"><i style="width:'+Math.max(3,Math.abs(i.value)/max*100)+'%"></i></div><span>'+i.detail+'</span></div>').join("");
 document.getElementById("warns").innerHTML=r.warnings.length?
  r.warnings.map(w=>'<div class="warn">'+t("w_"+w)+'</div>').join(""):
  '<p class="ok">'+t("no_warnings")+'</p>';}
async function runDemo(){const r=await fetch("/api/demo");const d=await r.json();
 document.getElementById("items").value=JSON.stringify(d.input.items,null,1);
 document.querySelectorAll("[data-param]").forEach(inp=>{if(d.input[inp.dataset.param]!==undefined)inp.value=d.input[inp.dataset.param]});
 render(d.result);}
document.getElementById("demo").onclick=runDemo;
document.getElementById("run").onclick=async()=>{
 let items; try{items=JSON.parse(document.getElementById("items").value)}catch(e){
  document.getElementById("err").textContent=t("invalid");return}
 document.getElementById("err").textContent="";
 const body={items}; document.querySelectorAll("[data-param]").forEach(inp=>body[inp.dataset.param]=parseFloat(inp.value));
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 render(await r.json());};
applyLang(lang); runDemo();
</script></body></html>
"##;

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"ara1855\",\"porta\":{}}}", PORTA)
}

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let resp = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body);
    let _ = stream.write_all(resp.as_bytes());
}

pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1855 Moving House Planner at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(he) = header_end {
                        if buf.len() >= he + content_length { break; }
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json", &health_json()),
            ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &demo_json()),
            ("POST", "/api/plan") => match parse(body) {
                Ok(v) => respond(&mut stream, "200 OK", "application/json", &resultado_json(&plan(&v))),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            },
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
}
