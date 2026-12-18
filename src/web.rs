use crate::nucleo::analyze;
use crate::{demo_result, json, AGENT, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;

/// Trilingual EN/PT/ES page (English default, saved preference).
pub const PAGE: &str = r##"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 1875 — Coastal Road Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#38bdf833,transparent),#070b16;color:#eef2ff}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px)}
h1{margin:0;font-size:clamp(26px,4vw,42px);letter-spacing:-.02em}h1 em{color:#38bdf8;font-style:normal}
.sub{color:#aab6d3;max-width:640px;margin:6px 0 0}.pill{display:inline-block;padding:5px 12px;border:1px solid #38bdf888;border-radius:999px;color:#38bdf8;font-size:13px}
.langs{display:flex;gap:6px;align-items:center;flex-wrap:wrap}.langs button{background:rgba(255,255,255,.07);color:#eef2ff;border:1px solid rgba(255,255,255,.2);padding:8px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#0b1020;border-color:#38bdf8}
.wrap{display:grid;gap:18px;padding:0 clamp(16px,4vw,44px) 34px;align-items:start}
@media(max-width:820px){.wrap{grid-template-columns:1fr!important}.hero{grid-column:auto!important;grid-row:auto!important}}
.card{background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.hero svg{width:100%;height:auto;display:block}.cap{color:#aab6d3;margin:10px 2px 0}
.ctl{display:block;margin:16px 0}.ctl span{color:#c7d2ee}.ctl b{color:#38bdf8;margin-left:8px;font-size:20px}
input[type=range]{width:100%;accent-color:#38bdf8;height:34px}
button.run{background:#38bdf8;color:#0b1020;border:0;border-radius:999px;padding:12px 24px;font-weight:800;cursor:pointer;font-size:16px}
.big{font-size:clamp(34px,5vw,54px);font-weight:850;color:#38bdf8;line-height:1.05;overflow-wrap:anywhere}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;align-items:baseline;padding:12px 0;border-bottom:1px solid rgba(255,255,255,.09)}
.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.12);overflow:hidden;flex:1 1 140px}.bar i{display:block;height:100%;background:linear-gradient(90deg,#38bdf8,#fff);border-radius:99px}
.mut{color:#aab6d3;font-size:14px}footer{padding:0 clamp(16px,4vw,44px) 30px;color:#8b98b8;font-size:14px}
.wrap{grid-template-columns:1.25fr .85fr}.hero{grid-row:span 2}
</style></head><body>
<header><div><span class="pill">ARA 1875 · 127.0.0.1:18750</span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><span class="mut" data-i18n="lang"></span><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main class="wrap">
<section class="card hero"><svg viewBox="0 0 640 260" role="img"><path d="M0 210 Q180 120 330 150 T640 60 L640 260 L0 260Z" fill="rgba(56,189,248,.16)"/><path d="M20 190 Q200 90 350 122 T620 36" fill="none" stroke="#38bdf8" stroke-width="10" stroke-linecap="round"/><path d="M20 226 q40-18 80 0 t80 0 t80 0 t80 0 t80 0 t80 0" fill="none" stroke="#38bdf8" stroke-width="3" opacity=".7"/><rect x="548" y="18" width="22" height="74" rx="6" fill="#fff"/><path d="M559 30 L640 6 L640 58Z" fill="rgba(255,255,255,.25)"/><circle id="heroMark" cx="350" cy="122" r="15" fill="none" stroke="#fff" stroke-width="3"/></svg><p class="cap" data-i18n="hero"></p></section>
<section class="card"><label class="ctl"><span data-i18n="slider1"></span><b id="val1"></b><input id="slider1" type="range" min="5" max="18" step="1" value="9" data-field="departure_hour" data-unit="h"></label><button class="run" id="runBtn" data-i18n="run"></button>
<p class="mut" data-i18n="best"></p><div class="big" id="best">—</div>
<p class="mut"><span data-i18n="primary"></span>: <b id="primary">—</b><br><span data-i18n="secondary"></span>: <b id="secondary">—</b></p></section>
<section class="card"><h2 data-i18n="results"></h2><div id="rows"></div>
<h3 data-i18n="warnings"></h3><ul id="warn"></ul></section>
</main><footer data-i18n="footer"></footer>
<script>
var I18N={en:{run:"Recalculate",results:"Results",score:"Score",best:"Best pick",warnings:"Warnings",none:"No warnings for this scenario.",footer:"Local only · 127.0.0.1 · no account, no tracking, your data never leaves this machine.",lang:"Language",primary:"Total distance",secondary:"Driving + stops",title:"Coastal Road Planner",subtitle:"Leave at the right hour and every viewpoint meets its tide.",hero:"The cliff curve: the road hugs the edge, the sea keeps the clock.",slider1:"Departure hour",v_ok:"In the tide window",v_tide:"Outside the tide window",v_wind:"Exposed cliff, strong wind likely",w_tide_window:"At least one stop falls outside its tide-safe window.",w_exposed_cliff:"A segment is highly exposed to cliff wind.",w_scarce_parking:"A top viewpoint has very few parking spots."},pt:{run:"Recalcular",results:"Resultados",score:"Pontuação",best:"Melhor escolha",warnings:"Alertas",none:"Sem alertas neste cenário.",footer:"Só local · 127.0.0.1 · sem conta, sem rastreio, seus dados nunca saem desta máquina.",lang:"Idioma",primary:"Distância total",secondary:"Direção + paradas",title:"Planejador de Estrada Costeira",subtitle:"Saia na hora certa e cada mirante encontra sua maré.",hero:"A curva da falésia: a estrada abraça a borda, o mar marca o relógio.",slider1:"Hora de partida",v_ok:"Dentro da janela de maré",v_tide:"Fora da janela de maré",v_wind:"Falésia exposta, vento forte provável",w_tide_window:"Ao menos uma parada cai fora da janela segura de maré.",w_exposed_cliff:"Um trecho é muito exposto ao vento da falésia.",w_scarce_parking:"Um mirante de topo tem pouquíssimas vagas."},es:{run:"Recalcular",results:"Resultados",score:"Puntuación",best:"Mejor opción",warnings:"Avisos",none:"Sin avisos en este escenario.",footer:"Solo local · 127.0.0.1 · sin cuenta, sin rastreo, tus datos nunca salen de esta máquina.",lang:"Idioma",primary:"Distancia total",secondary:"Conducción + paradas",title:"Planificador de Carretera Costera",subtitle:"Sal a la hora justa y cada mirador encuentra su marea.",hero:"La curva del acantilado: la carretera abraza el borde, el mar marca el reloj.",slider1:"Hora de salida",v_ok:"Dentro de la ventana de marea",v_tide:"Fuera de la ventana de marea",v_wind:"Acantilado expuesto, viento fuerte probable",w_tide_window:"Al menos una parada cae fuera de su ventana segura de marea.",w_exposed_cliff:"Un tramo está muy expuesto al viento del acantilado.",w_scarce_parking:"Un mirador destacado tiene muy pocas plazas."}};
var DEMO={"departure_hour":9,"segments":[{"name":"Cliff Gate","km":18,"viewpoint":92,"tide_safe_from":7,"tide_safe_until":17,"exposure":80,"parking":12},{"name":"Harbour Bend","km":12,"viewpoint":78,"tide_safe_from":6,"tide_safe_until":19,"exposure":35,"parking":40},{"name":"Dune Straight","km":22,"viewpoint":64,"tide_safe_from":8,"tide_safe_until":16,"exposure":55,"parking":25},{"name":"Lighthouse Point","km":9,"viewpoint":97,"tide_safe_from":9,"tide_safe_until":15,"exposure":70,"parking":8},{"name":"Estuary Crossing","km":15,"viewpoint":71,"tide_safe_from":7,"tide_safe_until":18,"exposure":28,"parking":55}]};
var lang=localStorage.getItem("ara1875-lang")||"en"; if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function applyLang(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.getAttribute("data-i18n"));});
 document.querySelectorAll("[data-lang]").forEach(function(b){b.className=b.getAttribute("data-lang")===lang?"on":"";});
 document.querySelectorAll("input[type=range]").forEach(function(s,i){document.getElementById("val"+(i+1)).textContent=s.value+s.getAttribute("data-unit");});}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara1875-lang",lang);applyLang();run();};});
function payload(){var p=JSON.parse(JSON.stringify(DEMO));
 document.querySelectorAll("input[type=range]").forEach(function(s){p[s.getAttribute("data-field")]=parseFloat(s.value);});return p;}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function run(){applyLang();
 var s=document.querySelector("input[type=range]");var mark=document.getElementById("heroMark");
 if(mark&&s){var f=(parseFloat(s.value)-parseFloat(s.min))/(parseFloat(s.max)-parseFloat(s.min)||1);
  if(mark.tagName==="circle")mark.setAttribute("cx",60+f*520);else mark.setAttribute("width",40+f*480);}
 fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
 .then(function(r){return r.json();}).then(function(d){
  document.getElementById("best").textContent=d.best;
  document.getElementById("primary").textContent=d.primary;
  document.getElementById("secondary").textContent=d.secondary;
  document.getElementById("rows").innerHTML=d.items.map(function(it){
   return '<div class="row"><b>'+esc(it.name)+'</b><span class="mut">'+esc(it.detail)+'</span><div class="bar"><i style="width:'+Math.max(0,Math.min(100,it.score))+'%"></i></div><span>'+t("score")+" "+it.score+'</span><span class="pill">'+esc(t("v_"+it.verdict))+"</span></div>";}).join("");
  document.getElementById("warn").innerHTML=d.warnings.length?d.warnings.map(function(w){return "<li>"+esc(t("w_"+w))+"</li>";}).join(""):"<li>"+esc(t("none"))+"</li>";
 }).catch(function(){document.getElementById("best").textContent="—";});}
document.getElementById("runBtn").onclick=run;
document.querySelectorAll("input[type=range]").forEach(function(s){s.oninput=run;});
applyLang();run();
</script></body></html>
"##;

pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1875 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = vec![0u8; 65536];
    let read = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..read]).to_string();
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let mut body = parts.next().unwrap_or("").to_string();
    let content_length: usize = head.lines()
        .find(|l| l.to_lowercase().starts_with("content-length:"))
        .and_then(|l| l.split(':').nth(1)).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    while body.len() < content_length {
        let mut more = vec![0u8; 8192];
        match s.read(&mut more) { Ok(0) | Err(_) => break,
            Ok(k) => body.push_str(&String::from_utf8_lossy(&more[..k])) }
    }
    let first = head.lines().next().unwrap_or("");
    let (code, ctype, payload) = if first.starts_with("GET / ") || first.starts_with("GET / HTTP") {
        (200, "text/html; charset=utf-8", PAGE.to_string())
    } else if first.starts_with("GET /api/health") {
        (200, "application/json", format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENT, PORT))
    } else if first.starts_with("GET /api/demo") {
        (200, "application/json", demo_result().to_json())
    } else if first.starts_with("POST /api/plan") {
        match json::parse(&body) {
            Ok(p) => (200, "application/json", analyze(&p).to_json()),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
        }
    } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, payload.len(), payload);
    let _ = s.write_all(resp.as_bytes());
}
