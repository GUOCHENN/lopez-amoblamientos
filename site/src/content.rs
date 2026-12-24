//! What the owner writes in `content/`.
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub nombre: String,
    pub ciudad: String,
    pub email: String,
    pub telefono: String,
    pub whatsapp: String,
    pub instagram: String,
    pub url: String,
    pub descripcion: String,
    pub rubros: Vec<String>,
    pub presentacion: String,
    pub consultas: Vec<String>,
    pub servicios: Vec<Service>,
    pub pasos: Vec<Step>,
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub titulo: String,
    pub texto: String,
    pub foto: String,
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub titulo: String,
    pub texto: String,
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub slug: String,
    pub titulo: String,
    pub tipo: String,
    pub lugar: String,
    pub material: String,
    pub medidas: String,
    pub texto: String,
    /// The first one is the cover.
    pub fotos: Vec<String>,
    #[serde(default)]
    pub antes: Option<String>,
    #[serde(default)]
    pub despues: Option<String>,
    #[serde(default)]
    pub ejemplo: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Works {
    trabajo: Vec<Work>,
}

pub fn load(root: &Path) -> Result<(Site, Vec<Work>), String> {
    fn read<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, String> {
        let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        toml::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
    }
    let site: Site = read(&root.join("content/sitio.toml"))?;
    let works: Works = read(&root.join("content/trabajos.toml"))?;
    let works = works.trabajo;
    if works.is_empty() {
        return Err("content/trabajos.toml: hace falta al menos un [[trabajo]]".into());
    }
    if !site.url.starts_with("https://") || !site.url.ends_with('/') {
        return Err("content/sitio.toml: url tiene que empezar con https:// y terminar en /".into());
    }
    if !site.whatsapp.bytes().all(|b| b.is_ascii_digit()) || site.whatsapp.len() < 8 {
        return Err("content/sitio.toml: whatsapp lleva solo cifras, con código de país".into());
    }
    for (i, w) in works.iter().enumerate() {
        let ok = !w.slug.is_empty() && w.slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !ok || works[..i].iter().any(|x| x.slug == w.slug) {
            return Err(format!("trabajo «{}»: el slug «{}» está repetido o usa algo más que a-z, 0-9 y guiones", w.titulo, w.slug));
        }
        if w.fotos.is_empty() || w.antes.is_some() != w.despues.is_some() {
            return Err(format!("trabajo «{}»: necesita al menos una foto, y «antes» y «despues» van juntos", w.titulo));
        }
    }
    Ok((site, works))
}

impl Site {
    pub fn whatsapp_link(&self, text: &str) -> String {
        format!("https://wa.me/{}?text={}", self.whatsapp, encode(text))
    }
    /// Contact details that are still the invented ones.
    pub fn pending(&self) -> Vec<String> {
        let mut v = vec![];
        if self.whatsapp.ends_with("00000000") {
            v.push("sitio.toml: el número de WhatsApp es de muestra; los botones no llegan a nadie".to_string());
        }
        v
    }
}
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
