use ara1863::json::parse;
use ara1863::nucleo::{atlas, AtlasResult, DEMO_JSON};
use ara1863::web::serve;
use std::process::ExitCode;

fn print_result(r: &AtlasResult) {
    println!("ARA 1863 — Historic Roads Atlas (demo, 2026-12-18)");
    for x in &r.roads {
        println!("- {:<26} {} · age {} y · {:.0} km · drive {:.1} h · {:.1} sites/100km · cond {}/5 · priority {:.1}",
            x.name, x.built_year, x.age, x.length_km, x.drive_hours, x.density, x.condition, x.priority);
    }
    println!("{} roads · {:.0} km of old road · oldest {} · {} heritage sites · avg priority {:.1}",
        r.roads.len(), r.total_km, r.oldest_year, r.total_sites, r.avg_priority);
    if !r.warnings.is_empty() { println!("warnings: {}", r.warnings.join(", ")); }
}

pub fn grafico_svg(r: &AtlasResult) -> String {
    let max = r.roads.iter().map(|x| x.priority).fold(1.0f64, f64::max);
    let h = 70 + r.roads.len() * 44;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\" font-family=\"sans-serif\">\n");
    out += &format!("<rect width=\"760\" height=\"{h}\" fill=\"#0a1120\"/>\n");
    out += "<text x=\"28\" y=\"38\" fill=\"#e8eefc\" font-size=\"21\" font-weight=\"bold\">ARA 1863 — preservation priority by road</text>\n";
    for (i, x) in r.roads.iter().enumerate() {
        let y = 62 + i * 44;
        let bw = (430.0 * x.priority / max) as i64;
        out += &format!("<text x=\"28\" y=\"{}\" fill=\"#a9b8d8\" font-size=\"14\">{}</text>\n", y + 17, x.name);
        out += &format!("<rect x=\"230\" y=\"{y}\" width=\"{bw}\" height=\"22\" rx=\"7\" fill=\"#d6c48f\"/>\n");
        out += &format!("<text x=\"{}\" y=\"{}\" fill=\"#e8eefc\" font-size=\"14\" font-weight=\"bold\">{:.1}</text>\n", 242 + bw, y + 17, x.priority);
    }
    out += "</svg>\n";
    out
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1863 1.0.0"),
        "demo" => print_result(&atlas(&parse(DEMO_JSON)?)?),
        "roads" => {
            let file = args.get(1).ok_or("usage: ara1863 roads exemplo/roads.json")?;
            let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            print_result(&atlas(&parse(&text)?)?);
        }
        "grafico" => {
            let out = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            let r = atlas(&parse(DEMO_JSON)?)?;
            std::fs::write(out, grafico_svg(&r)).map_err(|e| e.to_string())?;
            println!("wrote {out}");
        }
        "serve" => serve().map_err(|e| e.to_string())?,
        _ => return Err("commands: demo | roads <file.json> | grafico [path] | serve | --version".into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
    }
}
