//! Runs in the browser. Pages are complete without it; this adds the measuring, the scroll scenes, the menu, the photo
//! viewer and the furniture planner.
mod engine;
mod plan;

use engine::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Element, Event, HtmlDialogElement, HtmlElement, HtmlImageElement, HtmlInputElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, KeyboardEvent, MouseEvent, PointerEvent, ResizeObserver};

/// CSS pixels to millimetres, written the Argentine way.
fn mm(px: f64) -> String {
    let n = (px * 25.4 / 96.0).round() as i64;
    if n >= 1000 { format!("{}.{:03}", n / 1000, n % 1000) } else { n.to_string() }
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[wasm_bindgen(start)]
pub fn main() {
    let Some(root) = doc().document_element().and_then(|e| e.dyn_into::<HtmlElement>().ok()) else { return };
    let moving = root.class_list().contains("mov");
    engine::start();
    header();
    ruler();
    measured();
    compare();
    contact();
    process(moving);
    lightbox();
    plan::start();
    services(moving);
    if moving {
        reveal();
        scenes();
        works();
        marquee();
        if matches("(pointer: fine)") {
            cursor(&root);
            magnetic();
            swatches();
        }
    }
    class(&root, "listo", true);
    // the works get taller than the browser knew when it jumped to an anchor
    if win().location().hash().is_ok_and(|h| h.len() > 1 && !h.contains('-')) {
        relayout();
        let go = Closure::once_into_js(|_: f64| {
            let id = win().location().hash().unwrap_or_default();
            if let Some(e) = doc().get_element_by_id(id.trim_start_matches('#')) {
                win().scroll_to_with_x_and_y(0.0, area(&e).top - 60.0);
            }
        });
        let _ = win().request_animation_frame(go.unchecked_ref());
    }
}

// ------------------------------------------------------------------------------------------------ always

fn header() {
    let (Some(bar), Some(menu), Some(burger)) = (one(".site-header"), one("#menu"), one(".burger")) else { return };
    struct Bar {
        el: HtmlElement,
        last: f64,
    }
    impl Moving for Bar {
        fn frame(&mut self, f: &Frame) -> bool {
            class(&self.el, "is-solid", f.y > 40.0);
            if (f.y - self.last).abs() > 2.0 || f.y < 240.0 {
                let open = self.el.class_list().contains("is-open");
                class(&self.el, "is-hidden", f.y > 240.0 && f.y > self.last && !open);
                self.last = f.y;
            }
            false
        }
    }
    add(Bar { el: bar.clone(), last: 0.0 });
    // whoever arrives with the keyboard sees where they are
    let b = bar.clone();
    on(&bar, "focusin", move |_: Event| class(&b, "is-hidden", false));

    let set = {
        let (bar, menu, burger) = (bar, menu.clone(), burger.clone());
        Rc::new(move |open: bool| {
            class(&bar, "is-open", open);
            class(&menu, "is-open", open);
            let _ = menu.toggle_attribute_with_force("inert", !open);
            let _ = burger.set_attribute("aria-expanded", if open { "true" } else { "false" });
            let _ = burger.set_attribute("aria-label", if open { "Cerrar menú" } else { "Abrir menú" });
            if let Some(b) = doc().body() {
                class(&b, "menu-open", open);
            }
        })
    };
    let is_open = {
        let m = menu.clone();
        move || m.class_list().contains("is-open")
    };
    let (s, o) = (set.clone(), is_open.clone());
    on(&burger, "click", move |_: Event| s(!o()));
    let s = set.clone();
    on(&menu, "click", move |e: Event| {
        if e.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|t| t.closest("a").ok().flatten()).is_some() {
            s(false);
        }
    });
    on(&doc(), "keydown", move |e: KeyboardEvent| {
        if e.key() == "Escape" && is_open() {
            set(false);
            let _ = burger.focus();
        }
    });
}

fn ruler() {
    let (Some(mark), Some(num)) = (one(".ruler-marker"), one(".ruler-marker b")) else { return };
    struct Ruler(HtmlElement, HtmlElement, f64);
    impl Moving for Ruler {
        fn measure(&mut self, _: &Frame) {
            self.2 = -1.0;
        }
        fn frame(&mut self, f: &Frame) -> bool {
            if f.y != self.2 {
                self.2 = f.y;
                let p = if f.total > f.vh { f.y / (f.total - f.vh) } else { 0.0 };
                css(&self.0, "transform", &format!("translate3d(0,{:.1}px,0)", p * (f.vh - 170.0)));
                self.1.set_text_content(Some(&mm(f.y / 10.0)));
            }
            false
        }
    }
    add(Ruler(mark, num, -1.0));
}

/// Dimension lines tell the real size of what they measure on this screen.
fn measured() {
    for e in all(".measured") {
        let Some(num) = within(&e, ".dim-label span").pop() else { continue };
        let wide = e.class_list().contains("measured-x");
        let el = e.clone();
        let c = Closure::<dyn FnMut()>::new(move || {
            let r = el.get_bounding_client_rect();
            num.set_text_content(Some(&mm(if wide { r.width() } else { r.height() })));
        });
        if let Ok(o) = ResizeObserver::new(c.as_ref().unchecked_ref()) {
            o.observe(&e);
            std::mem::forget(o);
        }
        c.forget();
    }
}

fn compare() {
    let Some(frame) = one(".compare") else { return };
    let (Some(before), Some(handle)) = (one(".compare-before"), one(".compare-handle")) else { return };
    let at = Rc::new(Cell::new(50.0));
    let set = {
        let (at, handle) = (at.clone(), handle.clone());
        Rc::new(move |v: f64| {
            let v = v.clamp(0.0, 100.0);
            at.set(v);
            css(&before, "clip-path", &format!("inset(0 {:.2}% 0 0)", 100.0 - v));
            css(&handle, "left", &format!("{v:.2}%"));
            let _ = handle.set_attribute("aria-valuenow", &format!("{v:.0}"));
        })
    };
    set(50.0);
    let from = {
        let (f, set) = (frame.clone(), set.clone());
        move |e: &PointerEvent| {
            let r = f.get_bounding_client_rect();
            set((f64::from(e.client_x()) - r.left()) / r.width() * 100.0);
        }
    };
    let (f, go) = (frame.clone(), from.clone());
    on(&frame, "pointerdown", move |e: PointerEvent| {
        let _ = f.set_pointer_capture(e.pointer_id());
        go(&e);
    });
    let f = frame.clone();
    on(&frame, "pointermove", move |e: PointerEvent| {
        if f.has_pointer_capture(e.pointer_id()) {
            from(&e);
        }
    });
    on_active(&handle, "keydown", move |e: KeyboardEvent| {
        let v = match e.key().as_str() {
            "ArrowLeft" | "ArrowDown" => at.get() - 5.0,
            "ArrowRight" | "ArrowUp" => at.get() + 5.0,
            "Home" => 0.0,
            "End" => 100.0,
            _ => return,
        };
        e.prevent_default();
        set(v);
    });
}

/// The contact form becomes one WhatsApp message.
fn contact() {
    let Some(form) = one(".contact-form") else { return };
    let f = form.clone();
    on_active(&form, "submit", move |e: Event| {
        e.prevent_default();
        let get = |k: &str| {
            let v = within(&f, &format!("[data-f={k}]")).into_iter().find_map(|x| match x.dyn_into::<HtmlInputElement>() {
                Ok(i) if i.type_() == "radio" => i.checked().then(|| i.value()),
                Ok(i) => Some(i.value()),
                Err(x) => js_sys::Reflect::get(&x, &"value".into()).ok().and_then(|v| v.as_string()),
            });
            v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        };
        let lines: Vec<String> = [
            get("name").map(|v| format!("Hola, soy {v}.")),
            get("type").map(|v| format!("Quiero consultar por: {v}.")),
            get("size").map(|v| format!("Medidas aproximadas: {v}.")),
            get("location").map(|v| format!("Zona: {v}.")),
            get("message"),
        ]
        .into_iter()
        .flatten()
        .collect();
        let url = format!("{}?text={}", f.get_attribute("action").unwrap_or_default(), String::from(js_sys::encode_uri_component(&lines.join("\n"))));
        let _ = win().open_with_url_and_target_and_features(&url, "_blank", "noopener");
        if let Some(p) = within(&f, "[role=status]").pop() {
            p.set_text_content(Some("Abrimos WhatsApp con tu mensaje. Si no se abrió, revisá que tu navegador permita ventanas nuevas."));
        }
    });
}

fn lightbox() {
    let Some(Ok(dialog)) = one(".lightbox").map(JsCast::dyn_into::<HtmlDialogElement>) else { return };
    let zooms = all(".gallery .zoom");
    let pics: Rc<Vec<HtmlImageElement>> = Rc::new(zooms.iter().filter_map(|z| within(z, "img").pop()?.dyn_into().ok()).collect());
    let Some(Ok(big)) = within(&dialog, "img").pop().map(JsCast::dyn_into::<HtmlImageElement>) else { return };
    let (Some(name), Some(count)) = (within(&dialog, "p b").pop(), within(&dialog, "p span").pop()) else { return };
    let at = Rc::new(Cell::new(0usize));
    let show = {
        let (pics, at) = (pics.clone(), at.clone());
        Rc::new(move |i: usize| {
            let Some(p) = pics.get(i) else { return };
            at.set(i);
            big.set_srcset(&p.srcset());
            big.set_sizes("92vw");
            big.set_src(&p.src());
            big.set_alt(&p.alt());
            name.set_text_content(Some(&p.alt()));
            count.set_text_content(Some(&format!("{} / {}", i + 1, pics.len())));
        })
    };
    let n = pics.len();
    let turn = {
        let (at, show) = (at.clone(), show.clone());
        Rc::new(move |d: usize| show((at.get() + d) % n.max(1)))
    };
    for (i, z) in zooms.iter().enumerate() {
        let (d, s) = (dialog.clone(), show.clone());
        on(z, "click", move |_: Event| {
            s(i);
            let _ = d.show_modal();
        });
    }
    for (sel, step) in [(".lb-prev", n.saturating_sub(1)), (".lb-next", 1)] {
        if let Some(b) = within(&dialog, sel).pop() {
            class(&b, "off", n < 2);
            b.set_hidden(n < 2);
            let t = turn.clone();
            on(&b, "click", move |_: Event| t(step));
        }
    }
    let t = turn.clone();
    on(&dialog, "keydown", move |e: KeyboardEvent| match e.key().as_str() {
        "ArrowLeft" => t(n.saturating_sub(1)),
        "ArrowRight" => t(1),
        _ => {}
    });
    // a click beside the picture or on × closes; a sideways swipe turns the page
    let d = dialog.clone();
    on(&dialog, "click", move |e: MouseEvent| {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        if t.class_list().contains("lightbox") || t.class_list().contains("lb-close") {
            d.close();
        }
    });
    let x0 = Rc::new(Cell::new(None));
    let x = x0.clone();
    on(&dialog, "pointerdown", move |e: PointerEvent| x.set((e.pointer_type() == "touch").then(|| e.client_x())));
    on(&dialog, "pointerup", move |e: PointerEvent| {
        if let Some(a) = x0.take() {
            let dx = e.client_x() - a;
            if dx.abs() > 50 {
                turn(if dx < 0 { 1 } else { n.saturating_sub(1) });
            }
        }
    });
}

fn process(moving: bool) {
    let steps = all(".step");
    let (Some(list), Some(track)) = (one(".process-steps"), one(".counter-track")) else { return };
    struct Steps {
        steps: Vec<(HtmlElement, Area)>,
        track: HtmlElement,
        shown: Option<usize>,
    }
    impl Moving for Steps {
        fn measure(&mut self, _: &Frame) {
            self.steps.iter_mut().for_each(|s| s.1 = area(&s.0));
        }
        fn frame(&mut self, f: &Frame) -> bool {
            let line = f.y + f.vh * 0.62;
            let i = self.steps.iter().rposition(|s| s.1.top <= line).unwrap_or(0);
            if self.shown != Some(i) {
                self.shown = Some(i);
                for (k, s) in self.steps.iter().enumerate() {
                    class(&s.0, "is-current", k == i);
                    class(&s.0, "is-past", k < i);
                }
                css(&self.track, "transform", &format!("translate3d(0,{:.3}%,0)", i as f64 * -100.0 / self.steps.len() as f64));
            }
            false
        }
    }
    add(Steps { steps: steps.into_iter().map(|s| (s, Area::default())).collect(), track, shown: None });
    if let (true, Some(l)) = (moving, one(".process-line i")) {
        Scrub::add(list, (0.0, 0.62), (1.0, 0.62), 0.0, move |p| css(&l, "transform", &format!("scaleY({p:.4})")));
    }
}

/// The list of services lights up under the pointer, with a photo that trails it.
fn services(moving: bool) {
    let Some(list) = one(".service-list") else { return };
    if !matches("(hover: hover) and (pointer: fine)") {
        return;
    }
    let rows = Rc::new(all(".service-row"));
    let pics = all(".service-preview img");
    let Some(box_) = one(".service-preview") else { return };
    let set = {
        let (rows, b) = (rows.clone(), box_.clone());
        Rc::new(move |i: Option<usize>| {
            for (k, r) in rows.iter().enumerate() {
                class(r, "is-active", Some(k) == i);
            }
            for (k, p) in pics.iter().enumerate() {
                class(p, "is-active", Some(k) == i);
            }
            class(&b, "is-visible", moving && i.is_some());
        })
    };
    for (i, r) in rows.iter().enumerate() {
        let s = set.clone();
        on(r, "pointerenter", move |_: Event| s(Some(i)));
    }
    on(&list, "pointerleave", move |_: Event| set(None));
    if moving {
        let b = box_.clone();
        let v = soft([6.5, 6.5, 5.0], move |[x, y, r]| css(&b, "transform", &format!("translate3d({x:.1}px,{y:.1}px,0) rotate({r:.2}deg)")));
        let last = Cell::new(0.0);
        on(&win(), "pointermove", move |e: PointerEvent| {
            let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
            aim(&v, [x, y, ((x - last.replace(x)) * 0.6).clamp(-10.0, 10.0)]);
        });
    }
}

// ------------------------------------------------------------------------------------------------ only with animations

fn reveal() {
    let c = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(|l: js_sys::Array, o: IntersectionObserver| {
        for e in l.iter().map(JsCast::unchecked_into::<IntersectionObserverEntry>) {
            if e.is_intersecting() {
                let _ = e.target().class_list().add_1("in");
                o.unobserve(&e.target());
            }
        }
    });
    let opt = IntersectionObserverInit::new();
    opt.set_root_margin("0px 0px -14% 0px");
    match IntersectionObserver::new_with_options(c.as_ref().unchecked_ref(), &opt) {
        Ok(o) => {
            all(".rev").iter().for_each(|e| o.observe(e));
            std::mem::forget(o);
        }
        Err(_) => all(".rev").iter().for_each(|e| class(e, "in", true)),
    }
    c.forget();
}

fn scenes() {
    let slide = |e: HtmlElement, unit: &'static str, a: f64, b: f64, more: &'static str| move |p: f64| css(&e, "transform", &format!("translate3d(0,{:.3}{unit},0){more}", lerp(a, b, p)));
    if let Some(h) = one(".hero") {
        for (sel, to) in [(".hero-photo img", 9.0), (".hero-copy", -18.0)] {
            if let Some(e) = one(sel) {
                Scrub::add(h.clone(), (0.0, 0.0), (1.0, 0.0), 0.0, slide(e, "%", 0.0, to, ""));
            }
        }
    }
    if let (Some(c), Some(i)) = (one(".project-cover"), one(".project-cover img")) {
        Scrub::add(c, (0.0, 0.3), (1.0, 0.0), 0.0, slide(i, "%", 0.0, 7.0, ""));
    }
    for f in all(".gallery figure") {
        if let Some(i) = within(&f, "img").pop() {
            Scrub::add(f, (0.0, 1.0), (1.0, 0.0), 0.0, slide(i, "%", -5.0, 5.0, " scale(1.12)"));
        }
    }
    // a text that fills in word by word
    for t in all(".fill") {
        let w = within(&t, ".word");
        let n = w.len() as f64;
        let low = if t.class_list().contains("statement-text") { 0.12 } else { 0.15 };
        let mut last = vec![-1.0; w.len()];
        Scrub::add(t, (0.0, 0.82), (1.0, 0.5), 0.0, move |p| {
            for (i, e) in w.iter().enumerate() {
                let o = lerp(low, 1.0, (p * (n + 6.0) - i as f64).clamp(0.0, 6.0) / 6.0);
                if o != last[i] {
                    last[i] = o;
                    css(e, "opacity", &format!("{o:.3}"));
                }
            }
        });
    }
    if let (Some(c), Some(t)) = (one(".cta"), one(".cta-title")) {
        Scrub::add(c, (0.0, 0.85), (0.0, 0.15), 0.0, move |p| css(&t, "--wdth", &format!("{:.2}", lerp(62.0, 125.0, p))));
    }
    if matches("(min-width: 900px)") {
        // the samples lie on a pile and are dealt out
        let l = all(".swatch");
        if let Some(b) = one(".swatches") {
            let mid = (l.len() as f64 - 1.0) / 2.0;
            Scrub::add(b, (0.0, 0.95), (0.0, 0.35), 5.0, move |p| {
                for (i, e) in l.iter().enumerate() {
                    let i = i as f64;
                    let q = 1.0 - p;
                    let v = if q == 0.0 { "none".to_string() } else { format!("translate({:.2}%,{:.1}px) rotate({:.2}deg)", (mid - i) * 60.0 * q, (120.0 + i * 30.0) * q, (i - mid) * 7.0 * q) };
                    css(e, "transform", &v);
                }
            });
        }
    } else {
        for m in all(".work-media") {
            let e = m.clone();
            Scrub::add(m, (0.0, 0.95), (0.0, 0.4), 0.0, move |p| {
                let q = 1.0 - p;
                css(&e, "clip-path", &format!("inset({:.2}% {:.2}%)", 12.0 * q, 8.0 * q));
            });
        }
    }
}

/// On a wide window the works pass sideways while the page scrolls down.
fn works() {
    let (Some(section), Some(frame), Some(track)) = (one(".works"), one(".works-frame"), one(".works-track")) else { return };
    struct Works {
        section: HtmlElement,
        track: HtmlElement,
        bar: Option<HtmlElement>,
        pics: Vec<(HtmlElement, HtmlElement, f64, f64)>,
        at: Area,
        far: f64,
        on: bool,
        x: Follow,
        shown: f64,
    }
    impl Moving for Works {
        fn measure(&mut self, f: &Frame) {
            self.on = f.vw >= 900.0;
            class(&self.section, "is-pinned", self.on);
            if !self.on {
                for e in std::iter::once(&self.section).chain([&self.track]).chain(self.pics.iter().map(|p| &p.1)) {
                    css(e, "height", "");
                    css(e, "transform", "");
                }
                return;
            }
            self.far = (f64::from(self.track.scroll_width()) - f.vw).max(0.0);
            css(&self.section, "height", &format!("{:.0}px", f.vh + self.far));
            self.at = Area { top: area(&self.section).top, h: self.far };
            for p in &mut self.pics {
                p.2 = f64::from(p.0.offset_left());
                p.3 = f64::from(p.0.offset_width());
            }
            self.shown = -1.0;
        }
        fn frame(&mut self, f: &Frame) -> bool {
            if !self.on {
                return false;
            }
            self.x.to = (f.y - self.at.top).clamp(0.0, self.far);
            let more = self.x.step(9.0, f.dt, 0.3);
            let x = self.x.now;
            if x != self.shown {
                self.shown = x;
                css(&self.track, "transform", &format!("translate3d({:.1}px,0,0)", -x));
                if let Some(b) = &self.bar {
                    css(b, "transform", &format!("scaleX({:.4})", x / self.far.max(1.0)));
                }
                for (_, img, left, w) in &self.pics {
                    let p = ((f.vw - (left - x)) / (f.vw + w)).clamp(0.0, 1.0);
                    css(img, "transform", &format!("translate3d({:.2}%,0,0)", lerp(-8.0, 8.0, p)));
                }
            }
            more
        }
    }
    let pics = all(".work-card").into_iter().filter_map(|c| Some((c.clone(), within(&c, "img").pop()?, 0.0, 0.0))).collect();
    // reaching a card with the keyboard brings it into the window
    let (s, t) = (section.clone(), track.clone());
    on(&track, "focusin", move |e: Event| {
        let Some(card) = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
        if s.class_list().contains("is-pinned") {
            let vw = f64::from(doc().document_element().map_or(0, |e| e.client_width()));
            let x = f64::from(card.offset_left()) - (vw - f64::from(card.offset_width())) / 2.0;
            let far = f64::from(t.scroll_width()) - vw;
            if card.matches(":focus-visible").unwrap_or(false) {
                win().scroll_to_with_x_and_y(0.0, area(&s).top + x.clamp(0.0, far.max(0.0)));
            }
        }
    });
    let _ = frame;
    add(Works { bar: one(".works-progress i"), section, track, pics, at: Area::default(), far: 0.0, on: false, x: Follow::default(), shown: -1.0 });
}

/// The band of trades runs on its own, faster and in the direction of the scroll.
fn marquee() {
    let (Some(el), Some(track)) = (one(".marquee"), one(".marquee-track")) else { return };
    struct Marquee {
        el: HtmlElement,
        track: HtmlElement,
        at: Area,
        half: f64,
        x: f64,
        dir: f64,
        pace: Follow,
        skew: Follow,
    }
    impl Moving for Marquee {
        fn measure(&mut self, _: &Frame) {
            self.at = area(&self.el);
            self.half = f64::from(self.track.scroll_width()) / 2.0;
        }
        fn frame(&mut self, f: &Frame) -> bool {
            if f.y + f.vh < self.at.top || f.y > self.at.top + self.at.h || self.half < 1.0 {
                return false;
            }
            if f.speed != 0.0 {
                self.dir = f.speed.signum();
            }
            self.pace.to = self.dir * (1.0 + f.speed.abs() / 250.0).min(7.0);
            self.skew.to = (f.speed / -300.0).clamp(-8.0, 8.0);
            self.pace.step(5.0, f.dt, 0.001);
            self.skew.step(8.0, f.dt, 0.01);
            self.x = (self.x + self.pace.now * self.half / 38.0 * f.dt).rem_euclid(self.half);
            css(&self.track, "transform", &format!("translate3d({:.1}px,0,0) skewX({:.2}deg)", -self.x, self.skew.now));
            true
        }
    }
    add(Marquee { el, track, at: Area::default(), half: 0.0, x: 0.0, dir: 1.0, pace: Follow { now: 1.0, to: 1.0 }, skew: Follow::default() });
}

fn cursor(root: &HtmlElement) {
    let (Some(ring), Some(dot), Some(label)) = (one(".cursor-ring"), one(".cursor-dot"), one(".cursor-ring span")) else { return };
    let r = ring.clone();
    let slow = soft([8.0, 8.0], move |[x, y]| css(&r, "transform", &format!("translate3d({x:.1}px,{y:.1}px,0)")));
    let d = dot.clone();
    let (r, first, root) = (ring.clone(), Cell::new(true), root.clone());
    let slow2 = slow.clone();
    let shown = {
        let (ring, dot) = (ring.clone(), dot.clone());
        move |on: bool| {
            class(&ring, "is-on", on);
            class(&dot, "is-on", on);
        }
    };
    let show = shown.clone();
    let html = root.clone();
    on(&win(), "pointermove", move |e: PointerEvent| {
        if e.pointer_type() == "touch" {
            return;
        }
        let (x, y) = (f64::from(e.client_x()), f64::from(e.client_y()));
        if first.replace(false) {
            class(&html, "has-cursor", true);
            slow2.borrow_mut().iter_mut().zip([x, y]).for_each(|(v, t)| v.now = t + 0.1);
        }
        css(&d, "transform", &format!("translate3d({x}px,{y}px,0)"));
        aim(&slow2, [x, y]);
        show(true);
    });
    on(&doc(), "pointerover", move |e: Event| {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let named = t.closest("[data-cursor]").ok().flatten();
        let hot = t.closest("a, button, input, select, textarea, label, summary, .mod, [role=slider]").ok().flatten().is_some();
        class(&r, "is-label", named.is_some());
        class(&r, "is-hover", hot && named.is_none());
        class(&dot, "is-hidden", named.is_some());
        if let Some(n) = named {
            label.set_text_content(n.get_attribute("data-cursor").as_deref());
        }
    });
    on(&root, "pointerleave", move |_: Event| shown(false));
}

fn magnetic() {
    for e in all(".magnetic") {
        let t = e.clone();
        let v = soft([7.0, 7.0], move |[x, y]| css(&t, "transform", &format!("translate3d({x:.1}px,{y:.1}px,0)")));
        let (el, m) = (e.clone(), v.clone());
        on(&e, "pointermove", move |p: PointerEvent| {
            let r = el.get_bounding_client_rect();
            let now = m.borrow().map(|x| x.now);
            aim(&m, [(f64::from(p.client_x()) - (r.left() - now[0] + r.width() / 2.0)) * 0.35, (f64::from(p.client_y()) - (r.top() - now[1] + r.height() / 2.0)) * 0.35]);
        });
        on(&e, "pointerleave", move |_: Event| aim(&v, [0.0, 0.0]));
    }
}

fn swatches() {
    for e in all(".swatch") {
        let Some(face) = within(&e, ".swatch-face").pop() else { continue };
        let f = face.clone();
        let v = soft([8.0, 8.0], move |[x, y]| css(&f, "transform", &format!("rotateX({x:.2}deg) rotateY({y:.2}deg)")));
        let (el, m) = (face.clone(), v.clone());
        on(&face, "pointermove", move |p: PointerEvent| {
            let r = el.get_bounding_client_rect();
            let (x, y) = ((f64::from(p.client_x()) - r.left()) / r.width() - 0.5, (f64::from(p.client_y()) - r.top()) / r.height() - 0.5);
            aim(&m, [y * -16.0, x * 18.0]);
            css(&el, "--gx", &format!("{:.0}%", x * 100.0 + 50.0));
            css(&el, "--gy", &format!("{:.0}%", y * 100.0 + 50.0));
        });
        on(&face, "pointerleave", move |_: Event| aim(&v, [0.0, 0.0]));
    }
}
