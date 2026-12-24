//! `lopez build` writes the whole site to `dist/`; `lopez serve` does it again after every change and shows it.
mod check;
mod content;
mod pages;
mod photos;
mod serve;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    time::{Instant, SystemTime},
};

const HELP: &str = "lopez: genera la web de Lopez Amoblamientos

  lopez build [--base /ruta/] [--out dist]   escribe la web completa
  lopez serve [--port 4321]                  la muestra en http://localhost:4321 y la rehace con cada cambio
  lopez check                                genera y revisa enlaces, imágenes y datos pendientes";

/// Every file of the finished site.
pub type Files = BTreeMap<String, Vec<u8>>;

/// FNV-1a: only to give files a new name when they change.
pub fn hash(b: &[u8]) -> String {
    let h = b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ u64::from(*x)).wrapping_mul(0x100_0000_01b3));
    format!("{:08x}", (h ^ (h >> 32)) as u32)
}
pub fn root() -> PathBuf {
    let here = std::env::current_dir().unwrap_or_default();
    here.ancestors().find(|p| p.join("content/sitio.toml").is_file()).map_or(here.clone(), Path::to_path_buf)
}
/// The year of today, from the days since 1970.
fn year() -> i64 {
    let days = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86400) as i64;
    let z = days + 719_468;
    let e = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    yoe + e * 400 + i64::from(doy >= 306)
}
/// Comments and indentation out; nothing that could change the meaning.
fn minify_css(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        rest = rest[i..].find("*/").map_or("", |j| &rest[i + j + 2..]);
    }
    out.push_str(rest);
    out.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n").replace("{\n", "{").replace(";\n", ";").replace(";}", "}").replace(",\n", ",")
}

/// The motion module: compiled for the browser, with the glue that loads it.
fn motion(root: &Path) -> Result<(String, Vec<u8>), String> {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let ok = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .current_dir(root)
        .args(["build", "-q", "-p", "motion", "--profile", "wasm", "--target", "wasm32-unknown-unknown", "--target-dir"])
        .arg(&target)
        .status()
        .map_err(|e| format!("cargo: {e}"))?
        .success();
    if !ok {
        return Err("no se pudo compilar motion (¿falta `rustup target add wasm32-unknown-unknown`?)".into());
    }
    let mut out = wasm_bindgen_cli_support::Bindgen::new()
        .input_path(target.join("wasm32-unknown-unknown/wasm/motion.wasm"))
        .web(true)
        .and_then(|b| b.typescript(false).remove_name_section(true).remove_producers_section(true).generate_output())
        .map_err(|e| format!("wasm-bindgen: {e:#}"))?;
    let js = out.js().to_string();
    Ok((js, out.wasm_mut().emit_wasm()))
}

pub fn build(root: &Path, base: Option<&str>, live: bool, motion: &(String, Vec<u8>)) -> Result<Files, String> {
    let (site, works) = content::load(root)?;
    let from_url = site.url.splitn(4, '/').nth(3).map_or("/".to_string(), |p| format!("/{p}"));
    let base = base.unwrap_or(&from_url);
    if !base.starts_with('/') || !base.ends_with('/') {
        return Err("--base tiene que empezar y terminar con /".into());
    }
    let read = |p: &str| std::fs::read(root.join("static").join(p)).map_err(|e| format!("static/{p}: {e}"));
    let mut files = Files::new();
    for f in ["logo.png", "archivo.woff2", "archivo-OFL.txt"] {
        files.insert(f.into(), read(f)?);
    }
    let css = minify_css(&String::from_utf8_lossy(&read("style.css")?));
    let mut named = |stem: &str, ext: &str, b: Vec<u8>| {
        let n = format!("{stem}-{}.{ext}", hash(&b));
        files.insert(n.clone(), b);
        n
    };
    let (css, js, wasm) = (named("style", "css", css.into_bytes()), named("motion", "js", motion.0.clone().into_bytes()), named("motion", "wasm", motion.1.clone()));

    let photos = photos::Photos::new(root.join("content/fotos"), base);
    let c = pages::Ctx { site: &site, works: &works, photos: &photos, base, css, js, wasm, year: year(), live };
    let mut paths = vec![String::new(), "servicios".into(), "medidas".into(), "contacto".into()];
    files.insert("index.html".into(), c.home()?.into_bytes());
    files.insert("servicios.html".into(), c.services_page()?.into_bytes());
    files.insert("medidas.html".into(), c.planner().into_bytes());
    files.insert("contacto.html".into(), c.contact().into_bytes());
    files.insert("404.html".into(), c.missing().into_bytes());
    for (i, w) in works.iter().enumerate() {
        files.insert(format!("proyectos/{}.html", w.slug), c.work(i)?.into_bytes());
        paths.push(format!("proyectos/{}", w.slug));
    }
    let urls: String = paths.iter().map(|p| format!("  <url><loc>{}{p}</loc></url>\n", site.url)).collect();
    files.insert("sitemap.xml".into(), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n").into_bytes());
    files.insert("robots.txt".into(), format!("User-agent: *\nAllow: /\n\nSitemap: {}sitemap.xml\n", site.url).into_bytes());
    let app = serde_json::json!({"name": site.nombre, "short_name": "Lopez", "lang": "es-AR", "start_url": base, "scope": base, "display": "minimal-ui", "background_color": "#e2d3b5", "theme_color": "#e2d3b5",
        "icons": [{"src": format!("{base}logo.png"), "sizes": "418x418", "type": "image/png"}]});
    files.insert("manifest.webmanifest".into(), app.to_string().into_bytes());
    files.insert(".nojekyll".into(), vec![]);
    files.extend(photos.files.take());
    Ok(files)
}

fn write(out: &Path, files: &Files) -> Result<(), String> {
    let e = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    // only a folder that this program made is emptied
    let mark = out.join(".lopez");
    if out.exists() {
        if !mark.exists() && std::fs::read_dir(out).map_err(|x| e(out, x))?.next().is_some() {
            return Err(format!("{} ya existe y no la generó este programa; elegí otra carpeta con --out", out.display()));
        }
        std::fs::remove_dir_all(out).map_err(|x| e(out, x))?;
    }
    std::fs::create_dir_all(out).map_err(|x| e(out, x))?;
    std::fs::write(&mark, "").map_err(|x| e(&mark, x))?;
    for (name, b) in files {
        let p = out.join(name);
        std::fs::create_dir_all(p.parent().unwrap_or(out)).map_err(|x| e(&p, x))?;
        std::fs::write(&p, b).map_err(|x| e(&p, x))?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let root = root();
    let t = Instant::now();
    match args.first().map(String::as_str) {
        Some("build") => {
            let files = build(&root, opt("--base").as_deref(), false, &motion(&root)?)?;
            let out = opt("--out").map_or_else(|| root.join("dist"), PathBuf::from);
            write(&out, &files)?;
            println!("{} archivos, {} KB en {} ({:.1} s)", files.len(), files.values().map(Vec::len).sum::<usize>() / 1024, out.display(), t.elapsed().as_secs_f64());
            Ok(())
        }
        Some("check") => {
            let files = build(&root, None, false, &motion(&root)?)?;
            let (site, works) = content::load(&root)?;
            let base = site.url.splitn(4, '/').nth(3).map_or("/".to_string(), |p| format!("/{p}"));
            for w in site.pending().into_iter().chain(works.iter().filter(|w| w.ejemplo).map(|w| format!("trabajos.toml: «{}» es un ejemplo con fotos de archivo", w.titulo))) {
                println!("pendiente  {w}");
            }
            let bad = check::problems(&files, &base);
            bad.iter().for_each(|b| println!("error      {b}"));
            if bad.is_empty() { println!("{} páginas revisadas, sin errores", files.keys().filter(|k| k.ends_with(".html")).count()); Ok(()) } else { Err(format!("{} errores", bad.len())) }
        }
        Some("serve") => serve::run(&root, opt("--port").and_then(|p| p.parse().ok()).unwrap_or(4321)),
        Some("--version" | "-V") => {
            println!("lopez {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("lopez: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn site(base: Option<&str>) -> Files {
        build(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/..")), base, false, &("export default 1".into(), vec![0])).unwrap()
    }
    #[test]
    fn every_link_and_picture_is_right() {
        assert_eq!(check::problems(&site(None), "/lopez-amoblamientos/"), Vec::<String>::new());
        assert_eq!(check::problems(&site(Some("/")), "/"), Vec::<String>::new());
    }
    #[test]
    fn the_old_addresses_still_exist() {
        let f = site(None);
        for p in ["index", "servicios", "contacto", "404", "proyectos/cocina-roble-natural", "proyectos/biblioteca-liniers", "proyectos/vestidor-belgrano", "proyectos/casa-chacarita"] {
            assert!(f.contains_key(&format!("{p}.html")), "{p}");
        }
        let h = String::from_utf8_lossy(&f["index.html"]);
        for id in ["trabajos", "servicios", "proceso", "contenido"] {
            assert!(h.contains(&format!("id=\"{id}\"")), "{id}");
        }
    }
    #[test]
    fn mistakes_are_found() {
        let mut f = Files::new();
        f.insert("index.html".into(), br##"<html lang="es"><head><title>a</title><meta name="description" content="x"></head><h1>x</h1><a href="/x/nada">n</a><a href="#no">n</a><img src="/x/y.png"><i id="a"></i><i id="a"></i>"##.to_vec());
        assert_eq!(check::problems(&f, "/x/").len(), 5);
    }
    #[test]
    fn styles_keep_their_meaning() {
        assert_eq!(minify_css("/* a */\na {\n  width: calc(1px + 2px);\n}\n/* b */ b > c { color: red; }"), "a {width: calc(1px + 2px)}\nb > c { color: red; }");
    }
    #[test]
    fn this_year() {
        assert!((2026..2100).contains(&year()));
    }
}
