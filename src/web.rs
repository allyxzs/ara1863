//! Local HTTP layer (127.0.0.1 only, stdlib TcpListener).
use crate::json::{escape, parse};
use crate::nucleo::{atlas, AtlasResult, DEMO_JSON};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 18630;
pub const PAGE: &str = "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>ARA 1863 — Historic Roads Atlas</title>\n<style>\n*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1100px 600px at 85% -10%,#d6c48f33,transparent),radial-gradient(800px 500px at -10% 110%,#b453092b,transparent),#070b14;color:#e8eefc}\n.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 48px}\nheader{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}\nh1{font-size:clamp(28px,4.5vw,46px);margin:2px 0;letter-spacing:-.02em}\n.sub{color:#a9b8d8;max-width:640px;line-height:1.5}\n.pill{display:inline-block;padding:5px 12px;border:1px solid #d6c48f88;border-radius:999px;color:#d6c48f;font-size:12px;letter-spacing:.14em;text-transform:uppercase}\n.langs{display:flex;gap:6px}.langs button{background:#ffffff14;color:#dbe7ff;border:1px solid #ffffff2b;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:700}\n.langs button.on{background:#d6c48f;color:#08111f;border-color:#d6c48f}\n.hero{margin:22px 0;background:linear-gradient(150deg,#ffffff14,#ffffff05);border:1px solid #ffffff22;border-radius:26px;padding:18px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0009}\n.hero svg{width:100%;height:auto;display:block}\n.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px}\n.card{background:linear-gradient(160deg,#ffffff12,#ffffff04);border:1px solid #ffffff20;border-radius:20px;padding:16px;backdrop-filter:blur(10px)}\n.big{font-size:38px;font-weight:800;color:#d6c48f;line-height:1.05;overflow-wrap:anywhere}\n.lbl{color:#9db1d6;font-size:12px;letter-spacing:.12em;text-transform:uppercase;margin-top:6px}\n.items{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:14px;margin-top:14px}\n.item h3{margin:0 0 8px;font-size:18px}.tag{float:right;background:#d6c48f26;color:#d6c48f;border:1px solid #d6c48f66;padding:3px 10px;border-radius:999px;font-size:12px;font-weight:700}\n.row{display:flex;justify-content:space-between;gap:10px;padding:5px 0;border-top:1px solid #ffffff14;color:#c6d4f2;flex-wrap:wrap}\n.row b{color:#fff}.warn{margin-top:14px;border:1px solid #fbbf2466;background:#fbbf2414;border-radius:16px;padding:12px 16px;color:#fde68a}\ntextarea{width:100%;min-height:130px;background:#0a1120;color:#dbe7ff;border:1px solid #ffffff2b;border-radius:16px;padding:12px;font-family:ui-monospace,monospace;font-size:13px}\n.btn{background:#d6c48f;color:#08111f;border:0;border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;margin-top:10px}\nh2{margin:30px 0 12px;font-size:22px}footer{color:#7e90b5;margin-top:34px;font-size:13px;line-height:1.6}\n.board:hover polygon{stroke:#fff;stroke-width:2}\n</style></head><body><div class=\"wrap\">\n<header><div><span class=\"pill\">ARA 1863 · 127.0.0.1:18630</span>\n<h1 data-i=\"title\"></h1><p class=\"sub\" data-i=\"slogan\"></p></div>\n<nav class=\"langs\" aria-label=\"Language\">\n<button data-lang=\"en\">EN</button><button data-lang=\"pt\">PT</button><button data-lang=\"es\">ES</button></nav></header>\n<section class=\"hero\"><svg viewBox=\"0 0 900 260\" role=\"img\" aria-label=\"old road signpost\">\n<rect x=\"438\" y=\"18\" width=\"16\" height=\"232\" rx=\"6\" fill=\"#785c3a\"/>\n<g font-family=\"sans-serif\" font-size=\"17\" font-weight=\"bold\">\n<g class=\"board\" data-board=\"Royal Ridge Road\" style=\"cursor:pointer\"><polygon points=\"454,34 780,34 812,54 780,74 454,74\" fill=\"#d6c48f\"/><text x=\"478\" y=\"60\" fill=\"#2a2110\">Royal Ridge Road · 1877</text></g>\n<g class=\"board\" data-board=\"Old Salt Route\" style=\"cursor:pointer\"><polygon points=\"438,88 150,88 118,108 150,128 438,128\" fill=\"#b45309\"/><text x=\"176\" y=\"114\" fill=\"#fff7e6\">Old Salt Route · 1903</text></g>\n<g class=\"board\" data-board=\"Coastal Post Road\" style=\"cursor:pointer\"><polygon points=\"454,142 740,142 772,162 740,182 454,182\" fill=\"#d6c48f\" opacity=\".85\"/><text x=\"478\" y=\"168\" fill=\"#2a2110\">Coastal Post Road · 1926</text></g>\n<g class=\"board\" data-board=\"Desert Telegraph Road\" style=\"cursor:pointer\"><polygon points=\"438,196 190,196 158,216 190,236 438,236\" fill=\"#b45309\" opacity=\".85\"/><text x=\"214\" y=\"222\" fill=\"#fff7e6\">Desert Telegraph Rd · 1911</text></g>\n</g><circle cx=\"446\" cy=\"54\" r=\"6\" fill=\"#2a2110\"/><circle cx=\"446\" cy=\"162\" r=\"6\" fill=\"#2a2110\"/>\n</svg><p class=\"sub\" data-i=\"heroNote\" style=\"margin:10px 4px 2px\"></p></section>\n<h2 data-i=\"summary\"></h2><section class=\"grid\" id=\"summary\"></section>\n<h2 data-i=\"items\"></h2><section class=\"items\" id=\"items\"></section>\n<div id=\"warn\"></div>\n<h2 data-i=\"tryTitle\"></h2><p class=\"sub\" data-i=\"tryNote\"></p>\n<textarea id=\"input\" spellcheck=\"false\"></textarea>\n<button class=\"btn\" id=\"run\" data-i=\"run\"></button> <span id=\"msg\" class=\"sub\"></span>\n<footer data-i=\"footer\"></footer></div>\n<script>\nconst I18N={\"en\":{\"title\":\"Historic Roads Atlas\",\"slogan\":\"Old highways and historic roads — age, heritage density and what to preserve first.\",\"heroNote\":\"The signpost: click a board. Priority below blends heritage density, condition and age — highest first.\",\"summary\":\"Atlas summary\",\"items\":\"Roads by preservation priority\",\"tryTitle\":\"Score your roads\",\"tryNote\":\"Paste roads JSON (built_year, length_km, surface paved/gravel/dirt, condition 1-5, heritage_sites).\",\"run\":\"Score roads\",\"done\":\"Scored.\",\"error\":\"Error\",\"warnings\":\"Watch out\",\"footer\":\"Local and private: runs only on 127.0.0.1, no telemetry. Check official sources before driving old roads.\",\"roads\":\"roads\",\"totalKm\":\"old road total\",\"oldest\":\"oldest road\",\"sites\":\"heritage sites\",\"avgPriority\":\"avg priority\",\"age\":\"Age\",\"length\":\"Length\",\"drive\":\"Drive time\",\"density\":\"Sites /100 km\",\"condition\":\"Condition\",\"priority\":\"Priority\",\"tag_preserve\":\"preserve first\",\"tag_watch\":\"watch\",\"tag_stable\":\"stable\",\"warn_condition\":\"A road is in poor condition (2/5 or worse) — survey before promoting it.\",\"warn_dirt\":\"A dirt-surface road: impassable after rain, plan season carefully.\",\"warn_long\":\"A road takes over 8 h to drive — split it into stages with stops.\",\"signMsg\":\"Signpost board\"},\"pt\":{\"title\":\"Atlas de Estradas Históricas\",\"slogan\":\"Estradas antigas e rodovias históricas — idade, densidade de patrimônio e o que preservar primeiro.\",\"heroNote\":\"A placa: clique numa tábua. A prioridade abaixo mistura densidade de patrimônio, condição e idade — maior primeiro.\",\"summary\":\"Resumo do atlas\",\"items\":\"Estradas por prioridade de preservação\",\"tryTitle\":\"Pontue suas estradas\",\"tryNote\":\"Cole JSON de estradas (built_year, length_km, surface paved/gravel/dirt, condition 1-5, heritage_sites).\",\"run\":\"Pontuar estradas\",\"done\":\"Pontuado.\",\"error\":\"Erro\",\"warnings\":\"Atenção\",\"footer\":\"Local e privado: roda só em 127.0.0.1, sem telemetria. Confira fontes oficiais antes de dirigir estradas antigas.\",\"roads\":\"estradas\",\"totalKm\":\"estrada antiga total\",\"oldest\":\"estrada mais antiga\",\"sites\":\"sítios de patrimônio\",\"avgPriority\":\"prioridade média\",\"age\":\"Idade\",\"length\":\"Comprimento\",\"drive\":\"Tempo de direção\",\"density\":\"Sítios /100 km\",\"condition\":\"Condição\",\"priority\":\"Prioridade\",\"tag_preserve\":\"preservar primeiro\",\"tag_watch\":\"observar\",\"tag_stable\":\"estável\",\"warn_condition\":\"Uma estrada está em má condição (2/5 ou pior) — vistorie antes de promovê-la.\",\"warn_dirt\":\"Estrada de terra: intransitável após chuva, planeje a estação com cuidado.\",\"warn_long\":\"Uma estrada leva mais de 8 h dirigindo — divida em etapas com paradas.\",\"signMsg\":\"Tábua da placa\"},\"es\":{\"title\":\"Atlas de Carreteras Históricas\",\"slogan\":\"Carreteras antiguas y rutas históricas — edad, densidad patrimonial y qué preservar primero.\",\"heroNote\":\"La señal: haz clic en una tabla. La prioridad abajo mezcla densidad patrimonial, estado y edad — mayor primero.\",\"summary\":\"Resumen del atlas\",\"items\":\"Carreteras por prioridad de preservación\",\"tryTitle\":\"Puntúa tus carreteras\",\"tryNote\":\"Pega JSON de carreteras (built_year, length_km, surface paved/gravel/dirt, condition 1-5, heritage_sites).\",\"run\":\"Puntuar carreteras\",\"done\":\"Puntuado.\",\"error\":\"Error\",\"warnings\":\"Atención\",\"footer\":\"Local y privado: se ejecuta solo en 127.0.0.1, sin telemetría. Consulta fuentes oficiales antes de conducir carreteras antiguas.\",\"roads\":\"carreteras\",\"totalKm\":\"carretera antigua total\",\"oldest\":\"carretera más antigua\",\"sites\":\"sitios patrimoniales\",\"avgPriority\":\"prioridad media\",\"age\":\"Edad\",\"length\":\"Longitud\",\"drive\":\"Tiempo de conducción\",\"density\":\"Sitios /100 km\",\"condition\":\"Estado\",\"priority\":\"Prioridad\",\"tag_preserve\":\"preservar primero\",\"tag_watch\":\"vigilar\",\"tag_stable\":\"estable\",\"warn_condition\":\"Una carretera está en mal estado (2/5 o peor) — inspecciónala antes de promoverla.\",\"warn_dirt\":\"Carretera de tierra: intransitable tras la lluvia, planifica la temporada con cuidado.\",\"warn_long\":\"Una carretera lleva más de 8 h conduciendo — divídela en etapas con paradas.\",\"signMsg\":\"Tabla de la señal\"}};\nlet lang=localStorage.getItem(\"ara1863-lang\")||\"en\"; if(!I18N[lang])lang=\"en\";\nlet data=null;\nconst $=s=>document.querySelector(s);\nfunction t(k){return (I18N[lang]&&I18N[lang][k])||I18N.en[k]||k}\nfunction esc(s){return String(s).replace(/[&<>\"]/g,c=>({\"&\":\"&amp;\",\"<\":\"&lt;\",\">\":\"&gt;\",'\"':\"&quot;\"}[c]))}\nfunction render(){\n document.documentElement.lang=lang===\"pt\"?\"pt-BR\":lang;\n document.querySelectorAll(\"[data-i]\").forEach(e=>e.textContent=t(e.dataset.i));\n document.querySelectorAll(\".langs button\").forEach(b=>b.classList.toggle(\"on\",b.dataset.lang===lang));\n if(!data)return;\n $(\"#summary\").innerHTML=data.summary.map(s=>`<div class=\"card\"><div class=\"big\">${esc(s.v)}</div><div class=\"lbl\">${esc(t(s.k))}</div></div>`).join(\"\");\n $(\"#items\").innerHTML=data.items.map(it=>`<article class=\"card item\"><span class=\"tag\">${esc(t(it.tag)||it.tag)}</span><h3>${esc(it.name)}</h3>`+\n   it.metrics.map(m=>`<div class=\"row\"><span>${esc(t(m.k))}</span><b>${esc(m.v)}</b></div>`).join(\"\")+\"</article>\").join(\"\");\n $(\"#warn\").innerHTML=(data.warnings&&data.warnings.length)?`<div class=\"warn\"><b>${esc(t(\"warnings\"))}</b><ul>`+data.warnings.map(x=>`<li>${esc(t(x)||x)}</li>`).join(\"\")+\"</ul></div>\":\"\";\n document.querySelectorAll(\".board\").forEach(g=>g.onclick=()=>{$(\"#msg\").textContent=t(\"signMsg\")+\": \"+g.dataset.board});\n}\ndocument.querySelectorAll(\".langs button\").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem(\"ara1863-lang\",lang);render()});\nfetch(\"/api/demo\").then(r=>r.json()).then(d=>{data=d;$(\"#input\").value=JSON.stringify(d.input,null,2);render()});\n$(\"#run\").onclick=async()=>{try{const body=$(\"#input\").value;JSON.parse(body);\n const r=await fetch(\"/api/roads\",{method:\"POST\",headers:{\"Content-Type\":\"application/json\"},body});\n if(!r.ok)throw new Error(await r.text()); data=await r.json(); $(\"#msg\").textContent=t(\"done\"); render();\n}catch(e){$(\"#msg\").textContent=t(\"error\")+\": \"+e.message}};\nrender();\n</script></body></html>\n";

pub fn payload(input_json: &str, r: &AtlasResult) -> String {
    let summary = format!(
        "[{{\"k\":\"roads\",\"v\":\"{}\"}},{{\"k\":\"totalKm\",\"v\":\"{:.0} km\"}},{{\"k\":\"oldest\",\"v\":\"{}\"}},{{\"k\":\"sites\",\"v\":\"{}\"}},{{\"k\":\"avgPriority\",\"v\":\"{:.1}\"}}]",
        r.roads.len(), r.total_km, r.oldest_year, r.total_sites, r.avg_priority);
    let items: Vec<String> = r.roads.iter().map(|x| format!(
        "{{\"name\":\"{}\",\"tag\":\"{}\",\"metrics\":[{{\"k\":\"age\",\"v\":\"{} y ({})\"}},{{\"k\":\"length\",\"v\":\"{:.0} km\"}},{{\"k\":\"drive\",\"v\":\"{:.1} h\"}},{{\"k\":\"density\",\"v\":\"{:.1}\"}},{{\"k\":\"condition\",\"v\":\"{}/5\"}},{{\"k\":\"priority\",\"v\":\"{:.1}\"}}]}}",
        escape(&x.name), x.tag, x.age, x.built_year, x.length_km, x.drive_hours, x.density, x.condition, x.priority
    )).collect();
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{w}\"")).collect();
    format!("{{\"summary\":{},\"items\":[{}],\"warnings\":[{}],\"input\":{}}}",
        summary, items.join(","), warnings.join(","), input_json)
}

/// Pure handler: (method, path, body) -> (status, content-type, body).
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1863\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => {
            let input = parse(DEMO_JSON).expect("demo json");
            let r = atlas(&input).expect("demo atlas");
            (200, "application/json", payload(DEMO_JSON, &r))
        }
        ("POST", "/api/roads") => match parse(body).and_then(|v| atlas(&v)) {
            Ok(r) => (200, "application/json", payload(body, &r)),
            Err(e) => (400, "text/plain; charset=utf-8", e),
        },
        _ => (404, "text/plain; charset=utf-8", "not found".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1863 Historic Roads Atlas at http://127.0.0.1:{PORTA}");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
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
        let mut line = head.lines().next().unwrap_or("").split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (status, ctype, resp) = handle(method, path, body);
        let reason = match status { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
        let _ = write!(stream,
            "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
            resp.len());
    }
    Ok(())
}
