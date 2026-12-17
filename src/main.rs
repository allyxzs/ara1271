use ara1271::grafico::chart_svg;
use ara1271::json::parse_stages;
use ara1271::nucleo::{demo_stages, diagnose, diagnosis_json, Diagnosis};
use ara1271::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(d: &Diagnosis, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1271 — Consultor de Recrutamento (demo, 2026-12-17)",
        "es" => "ARA 1271 — Consultor de Reclutamiento (demo, 2026-12-17)",
        _ => "ARA 1271 — Recruitment Consultant (demo, 2026-12-17)",
    };
    println!("{}", title);
    for s in &d.stages {
        println!(
            "- {:<16} {:>4} entered -> {:>4} passed ({:>5.1}% pass, {:>4.1} d avg, {:>3} waiting){}",
            s.name, s.entered, s.passed, s.conversion * 100.0, s.avg_days, s.waiting,
            if s.is_bottleneck { "  <-- BOTTLENECK" } else { "" }
        );
    }
    println!(
        "health {:.2}/100 ({}) · bottleneck {} (score {:.4}) · overall conversion {:.1}% · {:.1} total avg days · {} waiting",
        d.health, d.grade, d.bottleneck, d.bottleneck_score,
        d.overall_conversion * 100.0, d.total_days, d.total_waiting
    );
    println!("recommendations: {}", d.recommendations.join(", "));
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12710").expect("bind 127.0.0.1:12710");
    println!("ARA 1271 Recruitment Consultant at http://127.0.0.1:12710");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1271\",\"porta\":12710}");
        } else if first.starts_with("GET /api/demo") {
            let d = diagnose(&demo_stages()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &diagnosis_json(&d));
        } else if first.starts_with("POST /api/diagnose") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_stages(body).and_then(|s| diagnose(&s)) {
                Ok(d) => respond(&mut stream, "200 OK", "application/json", &diagnosis_json(&d)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1271::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1271 1.0.0"),
        "demo" => show(&diagnose(&demo_stages()).unwrap(), lang),
        "diagnose" | "diagnosticar" => {
            let path = args.get(1).expect("usage: ara1271 diagnose exemplo/funnel.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let stages = parse_stages(&raw).expect("parse stages");
            show(&diagnose(&stages).expect("diagnose"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_stages())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | diagnose <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
