//! The furniture planner: form in, drawing out. The design lives in the address, so a link brings it back.
use crate::engine::*;
use planner::{Design, Kind};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Event, HtmlElement, HtmlInputElement, KeyboardEvent};

struct Plan {
    root: HtmlElement,
    d: Design,
}
fn input(e: HtmlElement) -> Option<HtmlInputElement> {
    e.dyn_into().ok()
}
impl Plan {
    fn el(&self, sel: &str) -> Option<HtmlElement> {
        within(&self.root, sel).into_iter().next()
    }
    fn link(&self) -> String {
        format!("{}#{}", self.root.get_attribute("data-url").unwrap_or_default(), self.d.code())
    }
    /// Everything on the page tells the same design; `typing` is the field that must not be touched.
    fn show(&self, typing: Option<&HtmlInputElement>) {
        let d = &self.d;
        let l = d.kind.limits();
        for (i, (k, v)) in [("w", d.w), ("h", d.h), ("d", d.d)].into_iter().enumerate() {
            for e in within(&self.root, &format!("[data-k={k}]")).into_iter().filter_map(input) {
                e.set_min(&l[i].0.to_string());
                e.set_max(&l[i].1.to_string());
                if typing != Some(&e) {
                    e.set_value(&v.to_string());
                }
            }
        }
        for e in within(&self.root, "[name=kind], [name=wood]").into_iter().filter_map(input) {
            e.set_checked(if e.name() == "kind" { e.value() == d.kind.key() } else { e.value() == d.wood.to_string() });
        }
        if let Some(o) = self.el("output") {
            o.set_text_content(Some(&d.fills.len().to_string()));
        }
        for (s, off) in [("-1", d.fills.len() == 1), ("1", d.fills.len() >= d.most())] {
            if let Some(b) = self.el(&format!("[data-step='{s}']")) {
                let _ = b.toggle_attribute_with_force("disabled", off);
            }
        }
        // the drawing is new; the focus stays on its module
        let focused = doc().active_element().and_then(|e| e.get_attribute("data-m"));
        if let Some(b) = self.el(".plan-draw") {
            b.set_inner_html(&d.svg());
            if let Some(m) = focused.and_then(|m| b.query_selector(&format!("[data-m='{m}']")).ok().flatten()) {
                if let Ok(f) = js_sys::Reflect::get(&m, &"focus".into()).and_then(|f| f.dyn_into::<js_sys::Function>()) {
                    let _ = f.call0(&m);
                }
            }
        }
        for (sel, t) in [(".plan-sum", d.summary()), (".plan-note", d.advice().unwrap_or_default())] {
            if let Some(e) = self.el(sel) {
                if e.text_content().as_deref() != Some(&t) {
                    e.set_text_content(Some(&t));
                }
            }
        }
        if let Some(e) = self.el(".plan-parts") {
            e.set_inner_html(&d.parts_html());
        }
        if let Some(a) = self.el(".plan-send") {
            let t = format!("Hola, armé este mueble en la web: {}.\n{}", d.summary(), self.link());
            let _ = a.set_attribute("href", &format!("https://wa.me/{}?text={}", self.root.get_attribute("data-phone").unwrap_or_default(), String::from(js_sys::encode_uri_component(&t))));
        }
        if let Ok(h) = win().history() {
            let _ = h.replace_state_with_url(&JsValue::NULL, "", Some(&format!("#{}", d.code())));
        }
    }
}

pub fn start() {
    let Some(root) = one(".plan") else { return };
    let from_link = || win().location().hash().ok().and_then(|h| Design::parse(h.trim_start_matches('#')));
    let linked = from_link();
    let p = Rc::new(RefCell::new(Plan { root: root.clone(), d: linked.clone().unwrap_or_else(|| Design::new(Kind::Placard)) }));
    if linked.is_some() {
        p.borrow().show(None);
    }
    let q = p.clone();
    on(&win(), "hashchange", move |_: Event| {
        if let Some(d) = from_link() {
            q.borrow_mut().d = d;
            q.borrow().show(None);
        }
    });
    let q = p.clone();
    on(&root, "input", move |e: Event| {
        let Some(i) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return };
        let mut p = q.borrow_mut();
        match (i.name().as_str(), i.get_attribute("data-k")) {
            ("kind", _) => {
                if let Some(k) = Kind::ALL.into_iter().find(|k| k.key() == i.value()) {
                    let wood = p.d.wood;
                    p.d = Design { wood, ..Design::new(k) };
                }
            }
            ("wood", _) => p.d.wood = i.value().parse().unwrap_or(0),
            (_, Some(k)) => {
                let Ok(v) = i.value().parse::<u32>() else { return };
                // half a number is not a measure yet
                if i.type_() == "number" && (v < i.min().parse().unwrap_or(0) || v > i.max().parse().unwrap_or(u32::MAX)) {
                    return;
                }
                let d = &mut p.d;
                let (w, h, dp) = match k.as_str() {
                    "w" => (v, d.h, d.d),
                    "h" => (d.w, v, d.d),
                    _ => (d.w, d.h, v),
                };
                d.set_size(w, h, dp);
            }
            _ => return,
        }
        p.show(Some(&i));
    });
    let q = p.clone();
    on(&root, "change", move |_: Event| q.borrow().show(None));
    let q = p.clone();
    on_active(&root, "submit", |e: Event| e.prevent_default());
    on(&root, "click", move |e: Event| {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let near = |sel: &str, k: &str| t.closest(sel).ok().flatten().and_then(|e| e.get_attribute(k));
        if let Some(m) = near("[data-m]", "data-m").and_then(|m| m.parse().ok()) {
            let mut p = q.borrow_mut();
            p.d.cycle(m);
            p.show(None);
        } else if let Some(s) = near("[data-step]", "data-step").and_then(|s| s.parse::<isize>().ok()) {
            let mut p = q.borrow_mut();
            let n = p.d.fills.len().saturating_add_signed(s);
            p.d.set_modules(n);
            p.show(None);
        } else if let Some(a) = near("[data-do]", "data-do") {
            if a == "print" {
                let _ = win().print();
            } else {
                let _ = win().navigator().clipboard().write_text(&q.borrow().link());
                t.set_text_content(Some("Enlace copiado"));
            }
        }
    });
    on_active(&root, "keydown", move |e: KeyboardEvent| {
        let m = e.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|t| t.get_attribute("data-m")).and_then(|m| m.parse().ok());
        if let (Some(m), "Enter" | " ") = (m, e.key().as_str()) {
            e.prevent_default();
            let mut p = p.borrow_mut();
            p.d.cycle(m);
            p.show(None);
        }
    });
}
