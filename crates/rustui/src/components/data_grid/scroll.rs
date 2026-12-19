//! Défilement du tableau : d'après `data-grid-scroll-area.tsx` (MIT, ReUI).

use super::{DataGridContext, use_data_grid};
use crate::cn;
use crate::components::misc::Orientation;
use crate::components::scroll_area::{Area, BarSkin, Skin, scroll_area, scroll_bar};
use crate::overlay::dom::{
    Frame, Slot, body, cleanup, current_of, listen_scroll, num, observe_size, scroll_of, set_style, style_of, target_of,
};
use crate::table::PinSide;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::web_sys::{self, Event, HtmlElement, PointerEvent};

const MIN_THUMB: f64 = 24.0;
/// Place laissée à la barre horizontale, écart compris.
const BAR_ROOM: f64 = 13.0;

const BAR: &str = "flex touch-none p-px transition-colors select-none data-[orientation=horizontal]:mb-px data-[orientation=horizontal]:h-[var(--data-grid-scrollbar-size,0.625rem)] data-[orientation=horizontal]:flex-col data-[orientation=horizontal]:border-t data-[orientation=horizontal]:border-t-transparent data-[orientation=vertical]:me-px data-[orientation=vertical]:h-full data-[orientation=vertical]:w-[var(--data-grid-scrollbar-size,0.625rem)] data-[orientation=vertical]:border-s data-[orientation=vertical]:border-s-transparent";
const THUMB: &str = "bg-border rounded-full relative flex-1 before:absolute before:-inset-0.5";

/// Directions dans lesquelles le tableau défile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataGridScrollOrientation {
    Horizontal,
    Vertical,
    #[default]
    Both,
}

/// Mesures de la barre verticale placée sous un en-tête fixe.
#[derive(Clone, Copy, Default, PartialEq)]
struct Track {
    header: f64,
    thumb: f64,
    top: f64,
    height: f64,
}

#[derive(Clone, Copy, Default)]
struct Grab {
    pointer: i32,
    from: f64,
    scroll: f64,
}

/// Barre verticale qui commence sous l'en-tête fixe au lieu de passer devant lui.
#[derive(Clone, Copy)]
struct Below {
    overflows: RwSignal<bool>,
    track: StoredValue<Track>,
    overlay: Slot,
    viewport: Slot,
    grab: StoredValue<Option<Grab>>,
}

fn part(root: &HtmlElement, selector: &str) -> Option<HtmlElement> {
    root.query_selector(selector).ok().flatten()?.dyn_into().ok()
}

/// Un pied fixe occupe le bas de la barre comme l'en-tête en occupe le haut.
fn sticky_footer(table: Option<&HtmlElement>) -> f64 {
    let Some(footer) = table.and_then(|table| part(table, ":scope > tfoot")) else { return 0.0 };
    let is_sticky = |el: &HtmlElement| style_of(el).get_property_value("position").is_ok_and(|at| at == "sticky");
    let sticky = is_sticky(&footer) || part(&footer, ":scope > tr > *").is_some_and(|cell| is_sticky(&cell));
    if sticky { footer.get_bounding_client_rect().height() } else { 0.0 }
}

impl Below {
    fn new() -> Self {
        Self {
            overflows: RwSignal::new(false),
            track: StoredValue::new(Track::default()),
            overlay: Slot::new(),
            viewport: Slot::new(),
            grab: StoredValue::new(None),
        }
    }

    /// Les mesures changent à chaque image du défilement : elles ne sont posées que sur la barre.
    fn draw(self) {
        let Some(overlay) = self.overlay.peek() else { return };
        let Track { header, thumb, top, height } = self.track.get_value();
        for (name, value) in
            [("header-height", header), ("thumb-height", thumb), ("thumb-top", top), ("track-height", height)]
        {
            set_style(&overlay, &format!("--data-grid-scrollbar-{name}"), Some(&format!("{}px", num(value))));
        }
    }

    fn keep(self, track: Track, overflows: bool) {
        if self.track.try_get_value().is_some_and(|last| last != track) {
            self.track.set_value(track);
            self.draw();
        }
        if self.overflows.try_get_untracked().is_some_and(|last| last != overflows) {
            self.overflows.set(overflows);
        }
    }

    fn sync(self, container: &HtmlElement, horizontal: bool) {
        let Some(viewport) = self.viewport.peek() else { return };
        let table = part(container, "[data-slot=\"data-grid-table\"]");
        let header = part(container, "[data-slot=\"data-grid-table\"] thead")
            .map_or(0.0, |header| header.get_bounding_client_rect().height());
        let footer = sticky_footer(table.as_ref());
        let shown = f64::from(viewport.client_height());
        let total = f64::from(viewport.scroll_height());
        let bar = if horizontal && viewport.scroll_width() > viewport.client_width() { BAR_ROOM } else { 0.0 };
        let height = (shown - header - footer.max(bar)).max(0.0);
        let hidden = (total - shown).max(0.0);
        if height == 0.0 || hidden == 0.0 {
            self.keep(Track { header, thumb: height, top: 0.0, height }, false);
            return;
        }
        let content = height.max(total - header - footer);
        let thumb = (height * (height / content)).max(MIN_THUMB).min(height);
        let course = (height - thumb).max(0.0);
        let top = if course > 0.0 { scroll_top(&viewport) / hidden * course } else { 0.0 };
        self.keep(Track { header, thumb, top, height }, true);
    }

    /// Pixels de contenu par pixel de barre.
    fn ratio(self) -> Option<(HtmlElement, f64, f64)> {
        let viewport = self.viewport.peek()?;
        let Track { thumb, height, .. } = self.track.get_value();
        let hidden = f64::from(viewport.scroll_height() - viewport.client_height()).max(0.0);
        let course = (height - thumb).max(0.0);
        (hidden > 0.0 && course > 0.0).then_some((viewport, hidden, course))
    }

    fn press_track(self, ev: &PointerEvent) {
        let Some(track) = current_of(ev).filter(|track| target_of(ev).as_ref() == Some(track.as_ref())) else {
            return;
        };
        ev.prevent_default();
        ev.stop_propagation();
        let at = f64::from(ev.client_y()) - track.get_bounding_client_rect().top() - self.track.get_value().thumb / 2.0;
        if let Some((viewport, hidden, course)) = self.ratio() {
            set_scroll_top(&viewport, at.clamp(0.0, course) / course * hidden);
        }
    }

    fn press_thumb(self, ev: &PointerEvent) {
        let (Some(viewport), Some(thumb)) = (self.viewport.peek(), current_of(ev)) else { return };
        ev.prevent_default();
        ev.stop_propagation();
        let _ = thumb.set_pointer_capture(ev.pointer_id());
        let grab = Grab { pointer: ev.pointer_id(), from: f64::from(ev.client_y()), scroll: scroll_top(&viewport) };
        self.grab.set_value(Some(grab));
        allow_selection(false);
    }

    fn pull(self, ev: &PointerEvent) {
        let Some(grab) = self.grab.get_value().filter(|grab| grab.pointer == ev.pointer_id()) else { return };
        if let Some((viewport, hidden, course)) = self.ratio() {
            let moved = (f64::from(ev.client_y()) - grab.from) / course * hidden;
            set_scroll_top(&viewport, (grab.scroll + moved).clamp(0.0, hidden));
        }
    }

    fn release(self) {
        if self.grab.try_update_value(Option::take).flatten().is_some() {
            allow_selection(true);
        }
    }

    fn view(self) -> impl IntoView {
        Effect::new(move |_| {
            self.overlay.get();
            self.draw();
        });
        let released = move |ev: PointerEvent| {
            if self.grab.get_value().is_some_and(|grab| grab.pointer == ev.pointer_id()) {
                self.release();
            }
        };
        view! {
            <div
                aria-hidden="true"
                class="pointer-events-none absolute inset-e-px top-(--data-grid-scrollbar-header-height) z-20 h-(--data-grid-scrollbar-track-height)"
                {..self.overlay.capture()}
            >
                <div
                    class="pointer-events-auto relative h-full w-[var(--data-grid-scrollbar-size,0.625rem)] touch-none p-px"
                    on:pointerdown=move |ev| self.press_track(&ev)
                >
                    <div
                        class="bg-border absolute end-px w-[calc(var(--data-grid-scrollbar-size,0.625rem)-0.1875rem)] top-(--data-grid-scrollbar-thumb-top) h-(--data-grid-scrollbar-thumb-height) rounded-full before:absolute before:-inset-0.5"
                        on:pointerdown=move |ev| self.press_thumb(&ev)
                        on:pointermove=move |ev| self.pull(&ev)
                        on:pointerup=released
                        on:pointercancel=released
                        on:lostpointercapture=move |_| self.release()
                    ></div>
                </div>
            </div>
        }
    }
}

fn scroll_top(el: &HtmlElement) -> f64 {
    scroll_of(el, "scrollTop")
}

fn set_scroll_top(el: &HtmlElement, top: f64) {
    let _ = js_sys::Reflect::set(el, &"scrollTop".into(), &top.into());
}

fn allow_selection(allowed: bool) {
    let value = if allowed { None } else { Some("none") };
    set_style(&body(), "user-select", value);
    set_style(&body(), "-webkit-user-select", value);
}

/// Rappelle `found` dès que le tableau apparaît dans la zone, s'il n'y est pas encore.
fn when_table_appears(container: &HtmlElement, found: impl Fn() + 'static) {
    let has_table = {
        let container = container.clone();
        move || part(&container, "[data-slot=\"data-grid-table\"] thead").is_some()
    };
    if has_table() {
        found();
        return;
    }
    let seen = std::cell::Cell::new(false);
    let callback = Closure::<dyn FnMut()>::new(move || {
        if !seen.get() && has_table() {
            seen.set(true);
            found();
        }
    });
    let Ok(observer) = web_sys::MutationObserver::new(callback.as_ref().unchecked_ref()) else { return };
    let options = web_sys::MutationObserverInit::new();
    options.set_child_list(true);
    options.set_subtree(true);
    let _ = observer.observe_with_options(container, &options);
    cleanup(move || {
        observer.disconnect();
        drop(callback);
    });
}

fn bars(grid: DataGridContext, area: Area, horizontal: bool, vertical: Signal<bool>) -> AnyView {
    // Les colonnes épinglées ne défilent pas : la barre horizontale ne couvre que les autres.
    let margins = Signal::derive(move || {
        if !grid.layout().columns_pinnable {
            return (0.0, 0.0);
        }
        grid.plan.with(|plan| (plan.width_of(PinSide::Start), plan.width_of(PinSide::End)))
    });
    let skin = BarSkin {
        slot: "data-grid-scrollbar",
        class: Signal::stored(BAR.to_string()),
        thumb_slot: "data-grid-thumb",
        thumb_class: THUMB,
        margins,
    };
    let below = BarSkin { margins: Signal::stored((0.0, 0.0)), ..skin };
    view! {
        {horizontal.then(|| scroll_bar(area, Orientation::Horizontal, skin))}
        {move || vertical.get().then(|| scroll_bar(area, Orientation::Vertical, below))}
    }
    .into_any()
}

/// Zone défilante d'un tableau. Sous un en-tête fixe, la barre verticale commence au niveau des lignes ;
/// avec des colonnes épinglées, la barre horizontale s'arrête à leur bord.
#[component]
pub fn DataGridScrollArea(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] orientation: DataGridScrollOrientation,
    children: Children,
) -> impl IntoView {
    let grid = use_data_grid();
    let horizontal = orientation != DataGridScrollOrientation::Vertical;
    let vertical = orientation != DataGridScrollOrientation::Horizontal;
    let own = Memo::new(move |_| vertical && grid.layout().header_sticky);
    let below = Below::new();
    let container = Slot::new();
    let frame = Frame::new();
    Effect::new(move |_| {
        let (Some(container), Some(viewport)) = (container.get(), below.viewport.get()) else { return };
        if !own.get() {
            below.keep(Track::default(), false);
            return;
        }
        let schedule = {
            let container = container.clone();
            move || {
                let container = container.clone();
                frame.request(move || below.sync(&container, horizontal));
            }
        };
        observe_size(&viewport, schedule.clone());
        crate::overlay::dom::hold(listen_scroll::<Event>(&viewport, "scroll", true, {
            let schedule = schedule.clone();
            move |_| schedule()
        }));
        schedule();
        when_table_appears(&container.clone(), move || {
            let sizes = "[data-slot=\"data-grid-table\"], [data-slot=\"data-grid-table\"] thead, [data-slot=\"data-grid-table-viewport\"]";
            for el in crate::overlay::dom::query_all(&container, sizes) {
                observe_size(&el, schedule.clone());
            }
            schedule();
        });
        cleanup(move || below.release());
    });
    let skin = Skin {
        slot: "data-grid-scroll-area",
        class: Signal::derive(move || cn!("relative", class.get().unwrap_or_default())),
        viewport_class: "size-full".to_string(),
        wraps_content: true,
        corner: false,
        overflows: Some(below.overflows.into()),
    };
    let native = Signal::derive(move || vertical && !own.get());
    let area = scroll_area(skin, children, move |area| {
        Effect::new(move |_| below.viewport.set(area.viewport.get()));
        bars(grid, area, horizontal, native)
    });
    view! {
        <div class="relative" {..container.capture()}>
            {area}
            {move || (own.get() && below.overflows.get()).then(|| below.view())}
        </div>
    }
}
