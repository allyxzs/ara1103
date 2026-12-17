use ara1103::grafico::chart_svg;
use ara1103::json::parse_profile;
use ara1103::nucleo::{build_plan, demo_profile, plan_json, step_name, Plan, Profile};
use ara1103::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(plan: &Plan, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1103 — Apoio de Sono Saudável (demo, 2026-12-17)",
        "es" => "ARA 1103 — Apoyo al Sueño Saludable (demo, 2026-12-17)",
        _ => "ARA 1103 — Healthy Sleep Support (demo, 2026-12-17)",
    };
    println!("{}", title);
    for s in &plan.steps {
        println!("- {}  {:>3} min  {}", s.start, s.duration, step_name(s.id, lang));
    }
    let tail = match lang {
        "pt" => format!(
            "desaceleração {} → apagar a luz {} · {} min (recomendado {} min, {})",
            plan.start, plan.bedtime, plan.total, plan.recommended, plan.adequacy
        ),
        "es" => format!(
            "desaceleración {} → apagar la luz {} · {} min (recomendado {} min, {})",
            plan.start, plan.bedtime, plan.total, plan.recommended, plan.adequacy
        ),
        _ => format!(
            "wind-down {} -> lights out {} · {} min (recommended {} min, {})",
            plan.start, plan.bedtime, plan.total, plan.recommended, plan.adequacy
        ),
    };
    println!("{}", tail);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11030").expect("bind 127.0.0.1:11030");
    println!("ARA 1103 Healthy Sleep Support at http://127.0.0.1:11030");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1103\",\"porta\":11030}",
            );
        } else if first.starts_with("GET /api/demo") {
            let plan = build_plan(&demo_profile()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &plan_json(&plan));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_profile(body).and_then(|p: Profile| build_plan(&p)) {
                Ok(plan) => respond(&mut stream, "200 OK", "application/json", &plan_json(&plan)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1103 1.0.0"),
        "demo" => show(&build_plan(&demo_profile()).unwrap(), lang),
        "plan" | "plano" => {
            let path = args.get(1).expect("usage: ara1103 plan exemplo/rotina.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let profile = parse_profile(&raw).expect("parse profile");
            show(&build_plan(&profile).expect("build plan"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
