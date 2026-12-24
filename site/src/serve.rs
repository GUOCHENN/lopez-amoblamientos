//! A small local server that rebuilds after each change. Only for looking at the site while working on it.
use crate::Files;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{Arc, RwLock},
    time::{Duration, SystemTime},
};

type Shared = Arc<RwLock<(u64, Files)>>;

fn newest(dirs: &[std::path::PathBuf]) -> SystemTime {
    let mut t = SystemTime::UNIX_EPOCH;
    let mut stack = dirs.to_vec();
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            match e.metadata() {
                Ok(m) if m.is_dir() => stack.push(e.path()),
                Ok(m) => t = t.max(m.modified().unwrap_or(t)),
                _ => {}
            }
        }
    }
    t
}
pub fn mime(p: &str) -> &'static str {
    match p.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" => "image/jpeg",
        "woff2" => "font/woff2",
        "xml" => "application/xml",
        "webmanifest" => "application/manifest+json",
        _ => "text/plain; charset=utf-8",
    }
}
/// The file GitHub Pages would serve for a path: (status, name).
pub fn find(files: &Files, path: &str) -> (u16, String) {
    let p = path.split(['?', '#']).next().unwrap_or("").trim_start_matches('/');
    let p = if p.is_empty() { "index.html".to_string() } else { p.to_string() };
    if files.contains_key(&p) {
        (200, p)
    } else if files.contains_key(&format!("{p}.html")) {
        (200, format!("{p}.html"))
    } else {
        (404, "404.html".into())
    }
}
fn answer(s: TcpStream, shared: &Shared) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut first = String::new();
    r.read_line(&mut first)?;
    loop {
        let mut l = String::new();
        if r.read_line(&mut l)? == 0 || l.trim().is_empty() {
            break;
        }
    }
    let path = first.split(' ').nth(1).unwrap_or("/").to_string();
    let d = shared.read().unwrap_or_else(|e| e.into_inner());
    let (code, kind, body) = if path == "/__version" {
        (200, "text/plain", d.0.to_string().into_bytes())
    } else {
        let (code, name) = find(&d.1, &path);
        (code, mime(&name), d.1.get(&name).cloned().unwrap_or_default())
    };
    drop(d);
    let mut s = s;
    write!(s, "HTTP/1.1 {code} {}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", if code == 200 { "OK" } else { "Not Found" }, body.len())?;
    if !first.starts_with("HEAD") {
        s.write_all(&body)?;
    }
    // let the browser finish reading before the connection goes away
    s.shutdown(std::net::Shutdown::Write)?;
    let _ = r.take(1 << 16).read_to_end(&mut vec![]);
    Ok(())
}
pub fn run(root: &Path, port: u16) -> Result<(), String> {
    let code = [root.join("motion/src"), root.join("planner/src")];
    let mut motion = crate::motion(root)?;
    let shared: Shared = Arc::new(RwLock::new((1, crate::build(root, Some("/"), true, &motion)?)));
    let l = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("puerto {port}: {e}"))?;
    println!("http://localhost:{port}  (Ctrl+C para terminar)");
    let s = shared.clone();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let s = s.clone();
            std::thread::spawn(move || answer(c, &s));
        }
    });
    let watched = [root.join("content"), root.join("static")];
    let (mut a, mut b) = (newest(&watched), newest(&code));
    loop {
        std::thread::sleep(Duration::from_millis(400));
        let (a2, b2) = (newest(&watched), newest(&code));
        if a2 == a && b2 == b {
            continue;
        }
        if b2 != b {
            match crate::motion(root) {
                Ok(m) => motion = m,
                Err(e) => println!("{e}"),
            }
        }
        (a, b) = (a2, b2);
        match crate::build(root, Some("/"), true, &motion) {
            Ok(f) => {
                let mut w = shared.write().unwrap_or_else(|e| e.into_inner());
                *w = (w.0 + 1, f);
                println!("actualizada");
            }
            Err(e) => println!("{e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses_work_like_on_github_pages() {
        let f: Files = ["index.html", "servicios.html", "proyectos/x.html", "logo.png", "404.html"].map(|k| (k.to_string(), vec![])).into();
        for (p, want) in [("/", "index.html"), ("/servicios?x=1", "servicios.html"), ("/proyectos/x", "proyectos/x.html"), ("/logo.png", "logo.png")] {
            assert_eq!(find(&f, p), (200, want.to_string()));
        }
        assert_eq!(find(&f, "/../../secreto"), (404, "404.html".into()));
    }
}
