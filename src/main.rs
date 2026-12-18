//! CLI: demo | check <file.json> | grafico [path] | serve [--port N] | --version
use ara2047::{analyze, demo_result, grafico_svg, handle, json, AGENT, PORT, VERSION};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::exit;

fn fail(msg: String) -> ! {
    eprintln!("{msg}");
    exit(1);
}

fn serve(port: u16) {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .unwrap_or_else(|e| fail(e.to_string()));
    println!("ARA 2047 AI Safety Checklist Builder at http://127.0.0.1:{port}");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(m) => {
                    buf.extend_from_slice(&chunk[..m]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0).min(1_000_000);
                                }
                            }
                        }
                    }
                    if let Some(end) = header_end {
                        if buf.len() >= end + content_length {
                            break;
                        }
                    }
                    if buf.len() > 1_100_000 {
                        break;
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
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
        let (status, ctype, payload) = handle(method, path, body);
        let reason = match status { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{payload}",
            payload.len());
        let _ = stream.write_all(response.as_bytes());
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" {
            i += 2;
        } else {
            args.push(raw[i].clone());
            i += 1;
        }
    }
    let cmd = args.first().map(String::as_str).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("{AGENT} {VERSION}"),
        "--help" | "help" => println!(
            "Usage: ara2047 demo | check <file.json> | grafico [path] | serve [--port N] | --version [--lang en|pt|es]"),
        "demo" => println!("{}", demo_result().to_json()),
        "check" => {
            let path = args.get(1).unwrap_or_else(|| fail("usage: ara2047 check <file.json>".into()));
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| fail(e.to_string()));
            let value = json::parse(&text).unwrap_or_else(|e| fail(e));
            match analyze(&value) {
                Ok(result) => println!("{}", result.to_json()),
                Err(e) => fail(e),
            }
        }
        "grafico" => match args.get(1) {
            Some(path) => std::fs::write(path, grafico_svg()).unwrap_or_else(|e| fail(e.to_string())),
            None => print!("{}", grafico_svg()),
        },
        "serve" => {
            let mut port = PORT;
            if let Some(pos) = args.iter().position(|a| a == "--port") {
                if let Some(v) = args.get(pos + 1) {
                    port = v.parse().unwrap_or_else(|_| fail("bad --port".into()));
                }
            }
            serve(port);
        }
        other => fail(format!("unknown command: {other}")),
    }
}
