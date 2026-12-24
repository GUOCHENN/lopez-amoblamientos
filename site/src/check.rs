//! Reads the finished pages again and looks for what a visitor would trip over.
use crate::Files;
use std::collections::HashSet;

fn attrs<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    let key = format!(" {name}=\"");
    html.match_indices(&key).filter_map(|(i, _)| html[i + key.len()..].split('"').next()).collect()
}
pub fn problems(files: &Files, base: &str) -> Vec<String> {
    let mut out = vec![];
    let text = |k: &str| files.get(k).map(|b| String::from_utf8_lossy(b).into_owned());
    let mut titles = HashSet::new();
    for (name, _) in files.iter().filter(|(k, _)| k.ends_with(".html")) {
        let h = text(name).unwrap_or_default();
        let ids = attrs(&h, "id");
        let mut seen = HashSet::new();
        for i in &ids {
            if !seen.insert(*i) {
                out.push(format!("{name}: id repetido «{i}»"));
            }
        }
        let srcset: Vec<&str> = attrs(&h, "srcset").into_iter().flat_map(|s| s.split(", ")).filter_map(|s| s.split(' ').next()).collect();
        for l in attrs(&h, "href").into_iter().chain(attrs(&h, "src")).chain(srcset) {
            if ["https://", "mailto:", "data:"].iter().any(|p| l.starts_with(p)) || l == "#" {
                continue;
            }
            let (path, frag) = l.split_once('#').unwrap_or((l, ""));
            let target = if path.is_empty() {
                name.clone()
            } else if let Some(p) = path.strip_prefix(base) {
                if p.is_empty() { "index.html".into() } else if files.contains_key(p) { p.into() } else { format!("{p}.html") }
            } else {
                out.push(format!("{name}: «{l}» sale de {base}"));
                continue;
            };
            match text(&target) {
                None => out.push(format!("{name}: «{l}» no lleva a ninguna parte")),
                Some(t) if !frag.is_empty() && !attrs(&t, "id").contains(&frag) => out.push(format!("{name}: «{l}» busca un id que no está")),
                _ => {}
            }
        }
        for tag in h.split("<img").skip(1).filter_map(|t| t.split('>').next()) {
            if !tag.contains(" alt=\"") {
                out.push(format!("{name}: imagen sin alt"));
            }
        }
        if h.matches("<h1").count() != 1 {
            out.push(format!("{name}: tiene que haber un solo h1"));
        }
        let title = h.split("<title>").nth(1).and_then(|t| t.split('<').next()).unwrap_or("");
        if title.is_empty() || !titles.insert(title.to_string()) || !h.contains("name=\"description\"") {
            out.push(format!("{name}: título vacío o repetido, o sin descripción"));
        }
    }
    out
}
