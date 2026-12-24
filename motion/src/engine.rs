//! The frame loop. It runs only while something still moves, so an open tab that nobody touches costs nothing.
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Document, Element, Event, EventTarget, HtmlElement, Window};

pub fn win() -> Window {
    web_sys::window().unwrap_throw()
}
pub fn doc() -> Document {
    win().document().unwrap_throw()
}
pub fn one(sel: &str) -> Option<HtmlElement> {
    doc().query_selector(sel).ok().flatten().and_then(|e| e.dyn_into().ok())
}
pub fn all(sel: &str) -> Vec<HtmlElement> {
    list(doc().query_selector_all(sel))
}
pub fn within(e: &Element, sel: &str) -> Vec<HtmlElement> {
    list(e.query_selector_all(sel))
}
fn list(l: Result<web_sys::NodeList, JsValue>) -> Vec<HtmlElement> {
    l.map(|l| (0..l.length()).filter_map(|i| l.item(i)?.dyn_into().ok()).collect()).unwrap_or_default()
}
pub fn matches(q: &str) -> bool {
    win().match_media(q).ok().flatten().is_some_and(|m| m.matches())
}
pub fn css(e: &HtmlElement, k: &str, v: &str) {
    let _ = e.style().set_property(k, v);
}
pub fn class(e: &HtmlElement, c: &str, on: bool) {
    let _ = e.class_list().toggle_with_force(c, on);
}
pub fn on<E: JsCast + 'static>(t: &EventTarget, name: &str, f: impl FnMut(E) + 'static) {
    listen(t, name, true, f);
}
/// A listener that may call `prevent_default`.
pub fn on_active<E: JsCast + 'static>(t: &EventTarget, name: &str, f: impl FnMut(E) + 'static) {
    listen(t, name, false, f);
}
fn listen<E: JsCast + 'static>(t: &EventTarget, name: &str, passive: bool, mut f: impl FnMut(E) + 'static) {
    let c = Closure::<dyn FnMut(Event)>::new(move |e: Event| f(e.unchecked_into()));
    let o = web_sys::AddEventListenerOptions::new();
    o.set_passive(passive);
    let _ = t.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &o);
    c.forget();
}

/// What every moving thing gets to know about this frame.
#[derive(Clone, Copy, Default)]
pub struct Frame {
    pub y: f64,
    pub vw: f64,
    pub vh: f64,
    /// Height of the document.
    pub total: f64,
    /// Seconds since the last frame.
    pub dt: f64,
    /// Scroll speed in px/s.
    pub speed: f64,
}
/// Position in the document, before any scrolling.
#[derive(Clone, Copy, Default)]
pub struct Area {
    pub top: f64,
    pub h: f64,
}
pub fn area(e: &Element) -> Area {
    let r = e.get_bounding_client_rect();
    Area { top: r.top() + win().scroll_y().unwrap_or(0.0), h: r.height() }
}

pub trait Moving {
    /// The layout changed: read positions again.
    fn measure(&mut self, _: &Frame) {}
    /// Draw one frame; true while it wants another one.
    fn frame(&mut self, f: &Frame) -> bool;
}

#[derive(Default)]
struct Stage {
    things: Vec<Box<dyn Moving>>,
    last: Option<(f64, f64)>,
    stale: bool,
    running: bool,
}
thread_local! {
    static STAGE: RefCell<Stage> = RefCell::default();
    static TICK: RefCell<Option<Closure<dyn FnMut(f64)>>> = const { RefCell::new(None) };
}

pub fn add(m: impl Moving + 'static) {
    STAGE.with(|s| {
        let mut s = s.borrow_mut();
        s.things.push(Box::new(m));
        s.stale = true;
    });
    wake();
}
/// Something changed: make sure the next frame gets drawn.
pub fn wake() {
    let start = STAGE.with(|s| s.try_borrow_mut().is_ok_and(|mut s| !std::mem::replace(&mut s.running, true)));
    if start {
        request();
    }
}
pub fn relayout() {
    STAGE.with(|s| {
        if let Ok(mut s) = s.try_borrow_mut() {
            s.stale = true;
        }
    });
    wake();
}
fn request() {
    TICK.with(|t| {
        if let Some(c) = &*t.borrow() {
            let _ = win().request_animation_frame(c.as_ref().unchecked_ref());
        }
    });
}
fn size(v: Result<JsValue, JsValue>) -> f64 {
    v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}
fn tick(now: f64) {
    let again = STAGE.with(|s| {
        let mut s = s.borrow_mut();
        let w = win();
        let y = w.scroll_y().unwrap_or(0.0);
        let (t0, y0) = s.last.unwrap_or((now - 16.0, y));
        let dt = ((now - t0) / 1000.0).clamp(0.001, 0.05);
        let total = doc().document_element().map_or(0.0, |e| f64::from(e.scroll_height()));
        let f = Frame { y, vw: size(w.inner_width()), vh: size(w.inner_height()), total, dt, speed: (y - y0) / dt };
        if std::mem::take(&mut s.stale) {
            s.things.iter_mut().for_each(|m| m.measure(&f));
        }
        let mut again = y != y0;
        for m in &mut s.things {
            again |= m.frame(&f);
        }
        again |= s.stale;
        s.last = again.then_some((now, y));
        s.running = again;
        again
    });
    if again {
        request();
    }
}
pub fn start() {
    TICK.with(|t| *t.borrow_mut() = Some(Closure::new(tick)));
    on(&win(), "scroll", |_: Event| wake());
    on(&win(), "resize", |_: Event| relayout());
    on(&win(), "load", |_: Event| relayout());
    let c = Closure::<dyn FnMut()>::new(relayout);
    if let (Ok(o), Some(b)) = (web_sys::ResizeObserver::new(c.as_ref().unchecked_ref()), doc().body()) {
        o.observe(&b);
        std::mem::forget(o);
    }
    c.forget();
}

/// Moves towards a value the same way at any frame rate. `rate` is how much of the way is left after a second: e^-rate.
#[derive(Clone, Copy, Default)]
pub struct Follow {
    pub now: f64,
    pub to: f64,
}
impl Follow {
    pub fn step(&mut self, rate: f64, dt: f64, near: f64) -> bool {
        self.now += (self.to - self.now) * (1.0 - (-rate * dt).exp());
        if (self.to - self.now).abs() < near {
            self.now = self.to;
        }
        self.now != self.to
    }
}

/// Progress 0..1 of an element through the window. An edge is (part of the element, part of the window): (0, 0.8) is
/// "its top at 80 % of the window".
pub struct Scrub<F: FnMut(f64)> {
    pub of: HtmlElement,
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// 0 follows the scroll exactly, otherwise the rate of `Follow`.
    pub soft: f64,
    pub draw: F,
    at: Area,
    pos: Follow,
    shown: f64,
}
impl<F: FnMut(f64) + 'static> Scrub<F> {
    pub fn add(of: HtmlElement, from: (f64, f64), to: (f64, f64), soft: f64, draw: F) {
        add(Scrub { of, from, to, soft, draw, at: Area::default(), pos: Follow { now: -1.0, to: -1.0 }, shown: -1.0 });
    }
}
pub fn progress(a: &Area, f: &Frame, from: (f64, f64), to: (f64, f64)) -> f64 {
    let s = a.top + a.h * from.0 - f.vh * from.1;
    let e = a.top + a.h * to.0 - f.vh * to.1;
    if e <= s { f64::from(u8::from(f.y >= s)) } else { ((f.y - s) / (e - s)).clamp(0.0, 1.0) }
}
impl<F: FnMut(f64)> Moving for Scrub<F> {
    fn measure(&mut self, _: &Frame) {
        self.at = area(&self.of);
        self.shown = -1.0;
    }
    fn frame(&mut self, f: &Frame) -> bool {
        self.pos.to = progress(&self.at, f, self.from, self.to);
        let moving = if self.soft == 0.0 || self.pos.now < 0.0 {
            self.pos.now = self.pos.to;
            false
        } else {
            self.pos.step(self.soft, f.dt, 0.0004)
        };
        if self.pos.now != self.shown {
            self.shown = self.pos.now;
            (self.draw)(self.shown);
        }
        moving
    }
}

/// Values that follow the pointer; shared between the listener and the frame loop.
pub struct Soft<const N: usize, F: FnMut([f64; N])> {
    pub v: Rc<RefCell<[Follow; N]>>,
    pub rate: [f64; N],
    pub draw: F,
}
impl<const N: usize, F: FnMut([f64; N])> Moving for Soft<N, F> {
    fn frame(&mut self, f: &Frame) -> bool {
        let mut v = self.v.borrow_mut();
        if v.iter().all(|x| x.now == x.to) {
            return false;
        }
        let mut more = false;
        for (x, r) in v.iter_mut().zip(self.rate) {
            more |= x.step(r, f.dt, 0.02);
        }
        (self.draw)(v.map(|x| x.now));
        more
    }
}
pub fn soft<const N: usize>(rate: [f64; N], draw: impl FnMut([f64; N]) + 'static) -> Rc<RefCell<[Follow; N]>> {
    let v = Rc::new(RefCell::new([Follow::default(); N]));
    add(Soft { v: v.clone(), rate, draw });
    v
}
pub fn aim<const N: usize>(v: &RefCell<[Follow; N]>, to: [f64; N]) {
    for (x, t) in v.borrow_mut().iter_mut().zip(to) {
        x.to = t;
    }
    wake();
}
