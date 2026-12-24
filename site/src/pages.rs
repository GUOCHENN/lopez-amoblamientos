//! Every page of the site. They work without any script; the motion module only adds to them.
use crate::{content::*, photos::Photos};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use planner::{Design, Kind, WOODS, Wood};
use serde_json::json;

pub struct Ctx<'a> {
    pub site: &'a Site,
    pub works: &'a [Work],
    pub photos: &'a Photos,
    /// Path the site hangs from, "/" or "/lopez-amoblamientos/".
    pub base: &'a str,
    pub css: String,
    pub js: String,
    pub wasm: String,
    pub year: i64,
    /// Reload the page when the generator runs again.
    pub live: bool,
}
type Page = Result<Markup, String>;

pub struct Head<'a> {
    /// "" for the first page, "servicios", "proyectos/x"
    pub path: &'a str,
    pub title: String,
    pub description: String,
    pub image: Option<String>,
    pub data: Vec<serde_json::Value>,
}

/// Decides before the first paint: animations on or off, first visit or not. If the motion module never arrives, the
/// class goes away again and everything is simply there.
const START: &str = "(function(d,m){if(!m('(prefers-reduced-motion: reduce)').matches){d.classList.add('mov');\
try{if(!sessionStorage.v&&d.hasAttribute('data-home')){d.classList.add('pre')}sessionStorage.v=1}catch(e){}\
setTimeout(function(){d.classList.contains('listo')||d.classList.remove('mov','pre')},6000)}})(document.documentElement,matchMedia)";

impl Ctx<'_> {
    fn u(&self, p: &str) -> String {
        format!("{}{p}", self.base)
    }
    fn abs(&self, p: &str) -> String {
        format!("{}{p}", self.site.url)
    }
    fn ask(&self) -> String {
        self.site.whatsapp_link("Hola, quiero consultar por un mueble a medida.")
    }
    fn img(&self, name: &str, alt: &str, sizes: &str, first: bool) -> Page {
        let p = self.photos.get(name)?;
        Ok(html! {
            img src=(p.src) srcset=(p.srcset) sizes=(sizes) alt=(alt) width=[p.size.map(|s| s.0)] height=[p.size.map(|s| s.1)]
                loading=[(!first).then_some("lazy")] fetchpriority=[first.then_some("high")] decoding="async";
        })
    }
    fn nav(&self) -> [(String, &'static str); 5] {
        [(self.u("#trabajos"), "Trabajos"), (self.u("servicios"), "Servicios"), (self.u("#proceso"), "Proceso"), (self.u("medidas"), "Medí tu mueble"), (self.u("contacto"), "Contacto")]
    }

    pub fn page(&self, h: Head, main: Markup) -> String {
        let s = self.site;
        let home = h.path.is_empty();
        let url = self.abs(h.path);
        let image = h.image.unwrap_or_else(|| self.abs("logo.png"));
        let here = self.u(h.path);
        html! {
            (DOCTYPE)
            html lang="es-AR" data-home[home] {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    title { (h.title) }
                    meta name="description" content=(h.description);
                    meta name="theme-color" content="#e2d3b5";
                    @if h.path == "404" { meta name="robots" content="noindex"; } @else { link rel="canonical" href=(url); }
                    link rel="icon" type="image/png" href=(self.u("logo.png"));
                    link rel="apple-touch-icon" href=(self.u("logo.png"));
                    link rel="manifest" href=(self.u("manifest.webmanifest"));
                    meta property="og:type" content="website";
                    meta property="og:locale" content="es_AR";
                    meta property="og:site_name" content=(s.nombre);
                    meta property="og:title" content=(h.title);
                    meta property="og:description" content=(h.description);
                    meta property="og:url" content=(url);
                    meta property="og:image" content=(image);
                    meta name="twitter:card" content="summary_large_image";
                    link rel="preload" as="font" type="font/woff2" crossorigin href=(self.u("archivo.woff2"));
                    link rel="preconnect" href="https://images.unsplash.com";
                    script { (PreEscaped(START)) }
                    link rel="stylesheet" href=(self.u(&self.css));
                    link rel="modulepreload" href=(self.u(&self.js));
                    @for d in &h.data { script type="application/ld+json" { (PreEscaped(d.to_string().replace("</", "<\\/"))) } }
                }
                body {
                    a.skip href="#contenido" { "Ir al contenido" }
                    @if home { (self.preloader()) }
                    (self.header(&here))
                    div.ruler aria-hidden="true" { div.ruler-marker { span { b { "0" } " cm" } } }
                    main #contenido tabindex="-1" { (main) }
                    (self.footer())
                    div.cursor-ring aria-hidden="true" { span {} }
                    div.cursor-dot aria-hidden="true" {}
                    script type="module" { (PreEscaped(format!("import a from {};a({{module_or_path:{}}})", json!(self.u(&self.js)), json!(self.u(&self.wasm))))) }
                    @if self.live { script { (PreEscaped("(async()=>{let v;for(;;){try{const n=await(await fetch('/__version')).text();if(v&&v!==n)location.reload();v=n}catch(e){}await new Promise(r=>setTimeout(r,700))}})()")) } }
                }
            }
        }
        .into_string()
    }

    fn preloader(&self) -> Markup {
        html! {
            div.preloader aria-hidden="true" {
                div.pre-inner {
                    span.pre-mask { span."pre-row pre-brand" { img src=(self.u("logo.png")) alt="" width="40" height="40"; (self.site.nombre) } }
                    span.pre-mask { span."pre-row pre-count" { span.pre-num {} small { "cm" } } }
                    span."pre-mask pre-mask-tape" { span."pre-row pre-tape-wrap" { span.pre-tape {} } }
                }
            }
        }
    }
    fn header(&self, here: &str) -> Markup {
        let s = self.site;
        html! {
            header.site-header {
                a.brand href=(self.base) aria-label={ (s.nombre) ", inicio" } {
                    img src=(self.u("logo.png")) alt="" width="40" height="40";
                    span { (s.nombre) }
                }
                nav.nav aria-label="Principal" {
                    @for (to, label) in self.nav() {
                        a href=(to) aria-current=[(to == here).then_some("page")] { span data-text=(label) { (label) } }
                    }
                }
                a."btn btn-tiza btn-small header-cta" href=(self.ask()) target="_blank" rel="noreferrer" { "WhatsApp" }
                button.burger type="button" aria-expanded="false" aria-controls="menu" aria-label="Abrir menú" { i {} i {} }
            }
            div #menu.menu inert {
                nav aria-label="Menú" {
                    span.menu-mask { a.menu-link href=(self.base) { "Inicio" } }
                    @for (to, label) in self.nav() { span.menu-mask { a.menu-link href=(to) { (label) } } }
                }
                div.menu-foot {
                    a href=(self.ask()) target="_blank" rel="noreferrer" { "WhatsApp" }
                    a href={ "mailto:" (s.email) } { (s.email) }
                    span { (s.ciudad) }
                }
            }
        }
    }
    fn footer(&self) -> Markup {
        let s = self.site;
        html! {
            footer.footer {
                div.footer-grid {
                    div.footer-about {
                        img src=(self.u("logo.png")) alt="" width="56" height="56" loading="lazy";
                        p { "Carpintería a medida en " (s.ciudad) ". Medimos, diseñamos, fabricamos e instalamos." }
                    }
                    nav.footer-col aria-label="Pie de página" { @for (to, label) in self.nav() { a href=(to) { (label) } } }
                    div.footer-col {
                        a href=(self.ask()) target="_blank" rel="noreferrer" { "WhatsApp" }
                        a href={ "mailto:" (s.email) } { (s.email) }
                        a href=(s.instagram) target="_blank" rel="noreferrer" { "Instagram" }
                    }
                }
                div.footer-mark.rev aria-hidden="true" {
                    @for (i, c) in s.nombre.chars().enumerate() { span.char style={ "--i:" (i) } { @if c == ' ' { (PreEscaped("&nbsp;")) } @else { (c) } } }
                }
                div.footer-bottom { span { "© " (self.year) " " (s.nombre) } a href="#" { "Volver arriba" } }
            }
        }
    }

    // ---------------------------------------------------------------------------------------------- sections

    fn hero(&self) -> Page {
        let s = self.site;
        Ok(html! {
            section.hero {
                div.hero-copy {
                    div."measured measured-x hero-measure" { h1.hero-title { (lines(&["Muebles", "a medida"])) } (dim()) }
                    p.hero-sub { "Cocinas, placares y muebles de madera diseñados para tu casa, fabricados en nuestro taller de " (s.ciudad) " e instalados por nosotros." }
                    div.hero-actions {
                        span.magnetic { a."btn btn-tiza" href=(self.ask()) target="_blank" rel="noreferrer" { "Pedir presupuesto" } }
                        a."btn btn-line" href=(self.u("medidas")) { "Medí tu mueble" }
                    }
                }
                div."measured measured-y hero-media" {
                    figure.hero-photo {
                        (self.img(&self.works[0].fotos[0], "Cocina de madera con frentes enmarcados e isla central", "(max-width: 899px) 92vw, 40vw", true)?)
                        span.kerf aria-hidden="true" {}
                    }
                    (dim())
                }
                p.hero-note { "La línea azul mide el título en tu pantalla. Así trabajamos: todo se mide." }
            }
        })
    }
    fn marquee(&self) -> Markup {
        let row = html! { @for w in &self.site.rubros { span.marquee-item { (w) i {} } } };
        html! {
            div.marquee role="img" aria-label=(self.site.rubros.join(", ")) { div.marquee-track aria-hidden="true" { (row) (row) } }
        }
    }
    fn works(&self) -> Page {
        Ok(html! {
            section #trabajos.works {
                div.works-frame { div.works-track {
                    header.works-head {
                        h2 { "Trabajos" }
                        p { "Cada encargo resuelve un espacio distinto. Entrá a cada uno para ver materiales, medidas y detalles." }
                        div.works-progress aria-hidden="true" { i {} }
                    }
                    @for (i, w) in self.works.iter().enumerate() {
                        a.work-card."work-card-low"[i % 2 == 1]."work-card-high"[i % 2 == 0] href=(self.u(&format!("proyectos/{}", w.slug))) data-cursor="Ver" {
                            div.work-media { (self.img(&w.fotos[0], "", "(max-width: 899px) 92vw, 41vw", false)?) }
                            div.work-info { h3 { (w.titulo) } p { (w.material) } span.work-size { (w.medidas) } }
                        }
                    }
                    a."work-card work-next" href=(self.u("contacto")) data-cursor="Hablemos" { span { "El próximo puede ser el tuyo." } b { "Contanos tu idea" } }
                } }
            }
        })
    }
    fn services(&self, heading: bool) -> Page {
        let l = &self.site.servicios;
        Ok(html! {
            section #servicios.services {
                @if heading { header.services-head { h2 { "Lo que hacemos" } p { "Si entra en tu casa y es de madera, probablemente lo podamos hacer." } } }
                ul.service-list.rev {
                    @for (i, x) in l.iter().enumerate() {
                        li.service-row style={ "--i:" (i) } {
                            @if heading { h3 { (x.titulo) } } @else { h2 { (x.titulo) } }
                            p { (x.texto) }
                            div.service-inline { (self.img(&x.foto, "", "92vw", false)?) }
                        }
                    }
                }
                div.service-preview aria-hidden="true" { @for x in l { (self.img(&x.foto, "", "280px", false)?) } }
            }
        })
    }
    fn process(&self) -> Markup {
        let l = &self.site.pasos;
        html! {
            section #proceso.process {
                div.process-aside {
                    h2 { "Cómo trabajamos" }
                    div.process-counter aria-hidden="true" {
                        span.counter-window { span.counter-track { @for i in 1..=l.len() { span { (format!("{i:02}")) } } } }
                        small { (format!("de {:02}", l.len())) }
                    }
                    p { "Un solo equipo, del primer mensaje al último tornillo." }
                }
                div.process-steps {
                    span.process-line aria-hidden="true" { i {} }
                    ol { @for (i, x) in l.iter().enumerate() {
                        li.step.rev { span.step-num aria-hidden="true" { (format!("{:02}", i + 1)) } h3 { (x.titulo) } p { (x.texto) } }
                    } }
                }
            }
        }
    }
    fn woods(&self) -> Markup {
        html! {
            section.woods {
                header.woods-head { h2 { "Las maderas" } p { "Elegimos el material según el uso: cada una tiene su veta, su tono y su forma de envejecer." } }
                div.swatches tabindex="0" role="group" aria-label="Muestras de madera" { @for (i, w) in WOODS.iter().enumerate() {
                    figure.swatch style={ "--i:" (i) } {
                        div.swatch-face { (wood(w, i * 11 + 3)) span.swatch-glare {} }
                        figcaption { strong { (w.name) } span { (w.note) } }
                    }
                } }
            }
        }
    }
    fn cta(&self) -> Markup {
        html! {
            section.cta {
                h2.cta-title { span { "¿Qué querés" } " " span { "construir?" } }
                div.cta-row.rev {
                    p { "Mandanos una foto del lugar y las medidas aproximadas. Te respondemos por WhatsApp para coordinar la visita." }
                    div.cta-actions {
                        span.magnetic { a."btn btn-tiza btn-large" href=(self.ask()) target="_blank" rel="noreferrer" { "Escribir por WhatsApp" } }
                        a."btn btn-line-light" href=(self.u("contacto")) { "Armar la consulta" }
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------------------------------------- pages

    fn business(&self) -> serde_json::Value {
        let s = self.site;
        let mut v = json!({"@context": "https://schema.org", "@type": "LocalBusiness", "@id": s.url, "name": s.nombre, "description": s.descripcion, "url": s.url, "image": self.abs("logo.png"),
            "email": s.email, "sameAs": [s.instagram],
            "address": {"@type": "PostalAddress", "addressLocality": "Las Flores", "addressRegion": "Buenos Aires", "addressCountry": "AR"},
            "areaServed": {"@type": "City", "name": "Las Flores"}});
        if s.pending().is_empty() {
            v["telephone"] = json!(s.telefono);
        }
        v
    }
    pub fn home(&self) -> Result<String, String> {
        let s = self.site;
        let body = html! {
            (self.hero()?)
            (self.marquee())
            section.statement { p.statement-aside.rev { (s.nombre) } p.statement-text.fill { (words(&s.presentacion)) } }
            (self.works()?) (self.services(true)?) (self.process()) (self.woods()) (self.cta())
        };
        Ok(self.page(Head { path: "", title: format!("{} | Muebles a medida en Las Flores", s.nombre), description: s.descripcion.clone(), image: Some(self.og(&self.works[0].fotos[0])?), data: vec![self.business()] }, body))
    }
    fn og(&self, photo: &str) -> Result<String, String> {
        let p = self.photos.get(photo)?;
        Ok(if p.size.is_some() { format!("{}{}", self.site.url, p.src.strip_prefix(self.base).unwrap_or(&p.src)) } else { p.src.replace("w=1600", "w=1200&h=630") })
    }
    pub fn services_page(&self) -> Result<String, String> {
        let body = html! {
            header."page-head" { h1 { (lines(&["Lo que", "hacemos"])) } p."page-lead fade-in" { "Cocinas, placares, bibliotecas y piezas a pedido. La regla es siempre la misma: se mide en el lugar, se fabrica en el taller y se instala con nuestras manos." } }
            (self.services(false)?) (self.process()) (self.woods()) (self.cta())
        };
        Ok(self.page(Head { path: "servicios", title: format!("Cocinas, placares y bibliotecas a medida | {}", self.site.nombre), description: "Qué hacemos y cómo trabajamos: medición en el lugar, plano, fabricación en el taller de Las Flores e instalación.".into(), image: None, data: vec![] }, body))
    }
    pub fn work(&self, i: usize) -> Result<String, String> {
        let w = &self.works[i];
        let next = &self.works[(i + 1) % self.works.len()];
        let path = format!("proyectos/{}", w.slug);
        let (a, b) = w.titulo.split_once(' ').unwrap_or((&w.titulo, ""));
        let title: Vec<&str> = [a, b].into_iter().filter(|x| !x.is_empty()).collect();
        let body = html! {
            article {
                header."page-head project-head" {
                    a."back fade-in" href=(self.u("#trabajos")) { "Todos los trabajos" }
                    h1 { (lines(&title)) }
                    dl."facts fade-in" { @for (k, v) in [("Tipo", &w.tipo), ("Material", &w.material), ("Medidas", &w.medidas), ("Ubicación", &w.lugar)] { div { dt { (k) } dd { (v) } } } }
                }
                div."measured measured-x project-cover-wrap" { figure.project-cover { (self.img(&w.fotos[0], &w.titulo, "94vw", true)?) } (dim()) }
                section.project-story { h2 { "El encargo" } p.fill { (words(&w.texto)) } }
                @if let (Some(a), Some(b)) = (&w.antes, &w.despues) {
                    section.project-compare {
                        h2 { "Antes y después" }
                        div.compare data-cursor="Arrastrá" {
                            (self.img(b, "Después de la intervención", "94vw", false)?)
                            div.compare-before { (self.img(a, "Antes de la intervención", "94vw", false)?) }
                            div.compare-handle role="slider" tabindex="0" aria-label="Comparar antes y después" aria-valuemin="0" aria-valuemax="100" aria-valuenow="50" { span { "Antes" } i {} span { "Después" } }
                        }
                    }
                }
                section.gallery {
                    @for (k, f) in w.fotos.iter().enumerate().skip(1) {
                        figure.rev { button.zoom type="button" aria-label={ "Ampliar la foto " (k) } data-cursor="Ampliar" { (self.img(f, &format!("{}, detalle {k}", w.titulo), if k % 3 == 1 { "94vw" } else { "(max-width: 899px) 92vw, 46vw" }, false)?) } }
                    }
                }
                a.next-project href=(self.u(&format!("proyectos/{}", next.slug))) data-cursor="Siguiente" {
                    span { "Siguiente trabajo" } strong { (next.titulo) } (self.img(&next.fotos[0], "", "26vw", false)?)
                }
                (self.cta())
            }
            dialog.lightbox aria-label={ "Fotos de " (w.titulo) } {
                img alt="";
                p { b {} span { "1 / 1" } }
                button.lb-prev type="button" aria-label="Foto anterior" { "←" }
                button.lb-next type="button" aria-label="Foto siguiente" { "→" }
                button.lb-close type="button" aria-label="Cerrar" { "×" }
            }
        };
        let img = self.og(&w.fotos[0])?;
        let data = vec![
            json!({"@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Trabajos", "item": self.abs("#trabajos")}, {"@type": "ListItem", "position": 2, "name": w.titulo, "item": self.abs(&path)}]}),
            json!({"@context": "https://schema.org", "@type": "CreativeWork", "name": w.titulo, "description": w.texto, "material": w.material, "image": img, "creator": {"@id": self.site.url}}),
        ];
        let first = w.texto.split_inclusive('.').next().unwrap_or(&w.texto).to_string();
        Ok(self.page(Head { path: &path, title: format!("{} | {}", w.titulo, self.site.nombre), description: format!("{first} {} en {}, {}.", w.tipo, w.material.to_lowercase(), w.lugar), image: Some(img), data }, body))
    }
    pub fn contact(&self) -> String {
        let s = self.site;
        let body = html! {
            div.contact {
                header."page-head contact-head" {
                    h1 { (lines(&["Contanos", "tu idea"])) }
                    p."page-lead fade-in" { "Completá lo que sepas y te armamos el mensaje para WhatsApp. Con una foto del lugar y medidas aproximadas ya podemos darte un primer número." }
                    ul."channels fade-in" {
                        li { span { "WhatsApp" } a href=(self.ask()) target="_blank" rel="noreferrer" { (s.telefono) } }
                        li { span { "Correo" } a href={ "mailto:" (s.email) } { (s.email) } }
                        li { span { "Taller" } p { (s.ciudad) } }
                    }
                }
                // without scripts the message field alone travels to WhatsApp
                form.contact-form action={ "https://wa.me/" (s.whatsapp) } method="get" target="_blank" {
                    label.form-field { span { "Tu nombre" } input required data-f="name" autocomplete="name"; }
                    fieldset.chips { legend { "¿Qué querés hacer?" } @for x in &s.consultas { label { input type="radio" data-f="type" name="tipo" form="" value=(x); (x) } } }
                    label.form-field { span { "Medidas aproximadas " em { "opcional" } } input data-f="size" placeholder="Ej.: pared de 3,20 m, alto 2,50 m"; }
                    p.form-hint { "¿Preferís dibujarlo? " a href=(self.u("medidas")) { "Medí tu mueble acá" } " y mandanos el plano." }
                    label.form-field { span { "Zona " em { "opcional" } } input data-f="location" autocomplete="address-level2" placeholder="Ej.: Las Flores, Saladillo, Azul"; }
                    label.form-field { span { "Contanos más" } textarea required name="text" data-f="message" rows="4" placeholder="Qué te imaginás, qué uso le vas a dar, para cuándo lo necesitás" {} }
                    div.form-submit {
                        span.magnetic { button."btn btn-tiza btn-large" type="submit" { "Enviar por WhatsApp" } }
                        p role="status" { "Se abre WhatsApp con el mensaje listo; solo tenés que enviarlo." }
                    }
                }
            }
        };
        self.page(Head { path: "contacto", title: format!("Contacto y presupuestos | {}", s.nombre), description: "Contanos qué mueble necesitás y te respondemos por WhatsApp para coordinar la medición.".into(), image: None, data: vec![self.business()] }, body)
    }
    pub fn planner(&self) -> String {
        let d = Design::new(Kind::Placard);
        let l = d.kind.limits();
        let body = html! {
            header."page-head plan-head" { h1 { (lines(&["Medí", "tu mueble"])) } p."page-lead fade-in" { "Poné las medidas de tu pared y armalo por módulos. Te queda un plano para mandarnos: después vamos a medir en serio." } }
            section.plan data-phone=(self.site.whatsapp) data-url=(self.abs("medidas")) {
                form.plan-form {
                    fieldset.chips { legend { "Qué es" } @for k in Kind::ALL { label { input type="radio" name="kind" value=(k.key()) checked[k == d.kind]; (k.label()) } } }
                    @for (i, (k, t)) in [("w", "Ancho"), ("h", "Alto"), ("d", "Profundidad")].into_iter().enumerate() {
                        div.range { label for={ "r-" (k) } { (t) }
                            input type="range" id={ "r-" (k) } data-k=(k) min=(l[i].0) max=(l[i].1) value=(l[i].2);
                            span { input type="number" data-k=(k) min=(l[i].0) max=(l[i].1) value=(l[i].2) aria-label={ (t) " en centímetros" }; " cm" } }
                    }
                    div.stepper { span #mods { "Módulos" } button type="button" data-step="-1" aria-label="Un módulo menos" { "−" } output aria-labelledby="mods" { (d.fills.len()) } button type="button" data-step="1" aria-label="Un módulo más" { "+" } }
                    fieldset.wood-pick { legend { "Madera" } @for (i, w) in WOODS.iter().enumerate() { label style={ "--c:" (w.base) ";--g:" (w.grain) } { input type="radio" name="wood" value=(i) checked[i == d.wood]; span { (w.name) } } } }
                    p.plan-note role="status" {}
                    div.plan-actions {
                        a."btn btn-tiza btn-large plan-send" href=(self.site.whatsapp_link(&format!("Hola, armé este mueble en la web: {}.", d.summary()))) target="_blank" rel="noreferrer" { "Mandar por WhatsApp" }
                        button."btn btn-line" type="button" data-do="copy" { "Copiar enlace" }
                        button."btn btn-line" type="button" data-do="print" { "Imprimir plano" }
                    }
                }
                div.plan-sheet {
                    div.plan-draw { (PreEscaped(d.svg())) }
                    p.plan-tip { "Tocá un módulo para cambiar lo que lleva adentro." }
                    p.plan-sum { (d.summary()) }
                    details { summary { "Lista de piezas orientativa" } div.plan-parts { (parts(&d)) } }
                }
            }
            noscript { p.plan-noscript { "Para cambiar las medidas hace falta JavaScript. También podés " a href=(self.u("contacto")) { "contarnos tu idea" } "." } }
            (self.cta())
        };
        self.page(Head { path: "medidas", title: format!("Medí tu mueble | {}", self.site.nombre), description: "Armá un placard, una biblioteca o una cocina con tus medidas, mirá el plano y mandalo por WhatsApp para pedir presupuesto.".into(), image: None, data: vec![] }, body)
    }
    pub fn missing(&self) -> String {
        let body = html! { div.not-found { h1 { "Esta página no existe." } a."btn btn-tiza" href=(self.base) { "Volver al inicio" } } };
        self.page(Head { path: "404", title: format!("Página no encontrada | {}", self.site.nombre), description: "Esta página no existe.".into(), image: None, data: vec![] }, body)
    }
}

pub fn parts(d: &Design) -> Markup {
    PreEscaped(d.parts_html())
}
fn lines(l: &[&str]) -> Markup {
    html! { @for (i, x) in l.iter().enumerate() { @if i > 0 { " " } span.line style={ "--i:" (i) } { span.line-inner { (x) } } } }
}
fn words(s: &str) -> Markup {
    html! { @for (i, w) in s.split_whitespace().enumerate() { @if i > 0 { " " } span.word { (w) } } }
}
fn dim() -> Markup {
    html! { span.dim aria-hidden="true" { i.dim-line {} b.dim-label { span { "–" } " mm" } } }
}
/// Fine fibres bent by slow noise give the grain; a broad layer adds the bands.
fn wood(w: &Wood, seed: usize) -> Markup {
    let c: Vec<String> = [1, 3, 5].iter().map(|i| format!("0 0 0 0 {:.3}", f64::from(u8::from_str_radix(&w.grain[*i..i + 2], 16).unwrap_or(0)) / 255.0)).collect();
    let tint = c.join(" ");
    let (freq, bend, a, b) = if w.flat { ("0.9 0.9", 0, "0.6 0 0 0 -0.22", "0 0 0 0 0") } else { ("0.42 0.006", 24, "3.2 0 0 0 -1.35", "2.4 0 0 0 -0.95") };
    PreEscaped(format!(
        r##"<svg class="wood-svg" viewBox="0 0 200 320" preserveAspectRatio="none" aria-hidden="true"><defs><filter id="g{seed}" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency="{freq}" numOctaves="2" seed="{seed}" result="l"/><feTurbulence type="fractalNoise" baseFrequency="0.014 0.018" numOctaves="2" seed="{}" result="w"/><feDisplacementMap in="l" in2="w" scale="{bend}" xChannelSelector="R" yChannelSelector="G" result="v"/><feColorMatrix in="v" type="matrix" values="{tint} {a}"/></filter><filter id="b{seed}" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency="0.05 0.0025" numOctaves="3" seed="{}"/><feColorMatrix type="matrix" values="{tint} {b}"/></filter><linearGradient id="s{seed}" x2="1" y2="1"><stop stop-color="#fff" stop-opacity=".2"/><stop offset=".45" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-opacity=".16"/></linearGradient></defs><rect width="200" height="320" fill="{}"/><rect width="200" height="320" filter="url(#b{seed})"/><rect width="200" height="320" filter="url(#g{seed})"/><rect width="200" height="320" fill="url(#s{seed})"/></svg>"##,
        seed + 3, seed + 7, w.base
    ))
}
