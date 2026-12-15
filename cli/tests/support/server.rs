// local stand-in for GitHub's release endpoints: one latest tag, and the
// files in one folder as that tag's assets
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

pub fn serve(assets: PathBuf, tag: Option<&str>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let tag = tag.map(str::to_string);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let Ok(reading) = stream.try_clone() else {
                continue;
            };
            let mut reader = BufReader::new(reading);
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).is_err() {
                continue;
            }
            loop {
                let mut header = String::new();
                match reader.read_line(&mut header) {
                    Ok(0) | Err(_) => break,
                    Ok(_) if header == "\r\n" => break,
                    Ok(_) => {}
                }
            }
            let path = request_line.split_whitespace().nth(1).unwrap_or("");
            let (status, body) = respond(path, &assets, tag.as_deref());
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(&body);
        }
    });
    base
}

fn respond(path: &str, assets: &Path, tag: Option<&str>) -> (&'static str, Vec<u8>) {
    let not_found = ("404 Not Found", Vec::new());
    let Some(tag) = tag else {
        return not_found;
    };
    if path == "/releases/latest" {
        let body = format!(r#"{{"tag_name":"{tag}","name":"atlas {tag}"}}"#);
        return ("200 OK", body.into_bytes());
    }
    let asset = path
        .strip_prefix("/releases/download/")
        .and_then(|rest| rest.strip_prefix(tag))
        .and_then(|rest| rest.strip_prefix('/'));
    match asset.and_then(|name| std::fs::read(assets.join(name)).ok()) {
        Some(bytes) => ("200 OK", bytes),
        None => not_found,
    }
}
