//! Curseur de valeurs : d'après `slider.tsx` (MIT, shadcn) et le curseur de Base UI (MIT).

use super::misc::Orientation;
use crate::behavior::{Controlled, auto_id, flag};
use crate::cn;
use crate::number::{NumberFormat, to_fixed};
use crate::overlay::dom::{
    Listener, RoundUp, Slot, active_element, contains, css, focus_visibly, listen, microtask, node_of, num,
    observe_size, px, style_of,
};
use crate::overlay::parts::live;
use leptos::context::Provider;
use leptos::leptos_dom::helpers::AnimationFrameRequestHandle;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, HtmlInputElement, KeyboardEvent, MouseEvent, PointerEvent, TouchEvent};
use send_wrapper::SendWrapper;

/// Place les poignées dès l'affichage du HTML, avant que la page ne soit vivante.
const PREHYDRATION: &str = include_str!("slider_prehydration.js");
const INPUT: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:100%;height:100%;margin:-1px;position:fixed;top:0;left:0";

/// Valeur de départ d'un curseur.
///
/// Une liste donne une poignée par nombre. Un nombre seul donne, comme dans la version d'origine, deux poignées
/// superposées : préférer `[50.0]` à `50.0`.
#[derive(Clone, Debug, PartialEq)]
pub enum SliderValue {
    Single(f64),
    Thumbs(Vec<f64>),
}

impl From<f64> for SliderValue {
    fn from(value: f64) -> Self {
        Self::Single(value)
    }
}
impl<const N: usize> From<[f64; N]> for SliderValue {
    fn from(values: [f64; N]) -> Self {
        Self::Thumbs(values.to_vec())
    }
}
impl From<Vec<f64>> for SliderValue {
    fn from(values: Vec<f64>) -> Self {
        Self::Thumbs(values)
    }
}

/// Bornes et pas du curseur.
#[derive(Clone, Copy, PartialEq)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    min_steps: f64,
}

impl Scale {
    /// Écart minimal entre deux poignées.
    fn gap(self) -> f64 {
        self.step * self.min_steps
    }

    fn percent(self, value: f64) -> f64 {
        (value - self.min) * 100.0 / (self.max - self.min)
    }

    fn to_step(self, value: f64) -> f64 {
        let nearest = ((value - self.min) / self.step).round_ties_up() * self.step + self.min;
        fixed(nearest, decimals(self.step).max(decimals(self.min)))
    }

    /// Valeurs après le déplacement de la poignée `index`, qui repousse ses voisines.
    fn push(self, values: &[f64], index: usize, next: f64) -> Vec<f64> {
        let mut out = values.to_vec();
        let (gap, last) = (self.gap(), out.len().saturating_sub(1));
        let room = |steps: usize| steps as f64 * gap;
        out[index] = clamp(next, self.min + room(index), self.max - room(last - index));
        for i in index + 1..=last {
            let low = out[i - 1] + gap;
            let mut wanted = out[i].max(low);
            if values[i] < wanted {
                wanted = values[i].max(low);
            }
            out[i] = clamp(wanted, low, self.max - room(last - i));
        }
        for i in (0..index).rev() {
            let high = out[i + 1] - gap;
            let mut wanted = out[i].min(high);
            if values[i] > wanted {
                wanted = values[i].min(high);
            }
            out[i] = clamp(wanted, self.min + room(i), high);
        }
        out.into_iter().map(|value| fixed(value, 12)).collect()
    }

    /// Vrai si les poignées gardent entre elles l'écart minimal.
    fn allows(self, values: &[f64]) -> bool {
        values.windows(2).all(|pair| (pair[0] - pair[1]).abs() >= self.gap())
    }
}

/// Comme JavaScript : la borne basse l'emporte si les bornes se croisent.
fn clamp(value: f64, low: f64, high: f64) -> f64 {
    value.min(high).max(low)
}

fn decimals(value: f64) -> usize {
    num(value.abs()).split_once('.').map_or(0, |(_, decimals)| decimals.len())
}

fn fixed(value: f64, decimals: usize) -> f64 {
    to_fixed(value, decimals).parse().unwrap_or(value)
}

#[derive(Clone, Copy)]
struct SliderContext {
    state: Controlled<Vec<f64>>,
    /// Valeurs triées, ou ramenées entre les bornes s'il n'y en a qu'une.
    values: Memo<Vec<f64>>,
    range: Signal<bool>,
    scale: Signal<Scale>,
    large_step: f64,
    vertical: Signal<bool>,
    disabled: Signal<bool>,
    name: MaybeProp<String>,
    label: MaybeProp<String>,
    on_commit: Option<Callback<Vec<f64>>>,
    live: ReadSignal<bool>,
    dragging: RwSignal<bool>,
    /// Poignée qui a le focus, -1 sinon.
    active: RwSignal<i32>,
    last_used: RwSignal<i32>,
    /// Position de la première et de la dernière poignée, en pourcentage du curseur.
    ends: RwSignal<(Option<f64>, Option<f64>)>,
    control: Slot,
    thumbs: StoredValue<Vec<(usize, Slot)>>,
    press: StoredValue<Press>,
    moving: StoredValue<Vec<SendWrapper<Listener>>>,
    frame: StoredValue<Option<AnimationFrameRequestHandle>>,
}

/// Geste en cours.
#[derive(Clone, Default)]
struct Press {
    thumb: Option<usize>,
    /// Distance entre le doigt et le centre de la poignée saisie.
    offset: Option<f64>,
    /// Demi-largeur de la poignée : le curseur s'arrête quand elle touche le bord.
    inset: f64,
    touch: Option<i32>,
    moves: u32,
    latest: Vec<f64>,
    changed: Option<Vec<f64>>,
}

impl SliderContext {
    fn activate(self, thumb: i32) {
        self.active.set(thumb);
        if thumb != -1 {
            self.last_used.set(thumb);
        }
    }

    fn thumb(self, index: usize) -> Option<HtmlElement> {
        self.thumbs.with_value(|all| all.iter().find(|(i, _)| *i == index).and_then(|(_, slot)| slot.peek()))
    }

    fn set(self, next: Vec<f64>) {
        if next == self.state.get_untracked() {
            return;
        }
        self.press.update_value(|press| press.changed = Some(next.clone()));
        self.state.set(next);
    }

    fn commit(self, fallback: Vec<f64>) {
        if let Some(callback) = self.on_commit {
            callback.run(self.press.with_value(|press| press.changed.clone()).unwrap_or(fallback));
        }
    }

    /// Valeur donnée au clavier ou par un outil d'assistance à la poignée `index`.
    fn input(self, value: f64, index: usize) {
        if value.is_nan() {
            return;
        }
        let scale = self.scale.get_untracked();
        let values = self.values.get_untracked();
        let mut value = clamp(value, scale.min, scale.max);
        let next = if self.range.get_untracked() {
            // Une voisine à zéro ne borne pas la poignée, comme dans la version d'origine.
            let beside = |i: Option<usize>| i.and_then(|i| values.get(i).copied()).filter(|v| *v != 0.0);
            let low = beside(index.checked_sub(1)).unwrap_or(f64::NEG_INFINITY);
            value = clamp(value, low, beside(Some(index + 1)).unwrap_or(f64::INFINITY));
            let mut all = values;
            if let Some(own) = all.get_mut(index) {
                *own = value;
            }
            all.sort_by(f64::total_cmp);
            all
        } else {
            vec![value]
        };
        if scale.allows(&next) {
            self.set(next.clone());
            self.commit(next);
        }
    }

    // ---------------------------------------------------------------- geste

    fn point(self, ev: &Event) -> Option<(f64, f64)> {
        if let Some(touch) = ev.dyn_ref::<TouchEvent>() {
            let id = self.press.with_value(|press| press.touch)?;
            let touches = touch.changed_touches();
            let touch = (0..touches.length()).filter_map(|i| touches.get(i)).find(|touch| touch.identifier() == id)?;
            return Some((f64::from(touch.client_x()), f64::from(touch.client_y())));
        }
        let ev = ev.dyn_ref::<MouseEvent>()?;
        Some((f64::from(ev.client_x()), f64::from(ev.client_y())))
    }

    /// Valeurs que donnerait le doigt à cette place.
    fn at(self, (x, y): (f64, f64)) -> Option<Vec<f64>> {
        let control = self.control.peek()?;
        let (scale, vertical) = (self.scale.get_untracked(), self.vertical.get_untracked());
        let (offset, inset, thumb) =
            self.press.with_value(|press| (press.offset.unwrap_or(0.0), press.inset, press.thumb));
        let bounds = control.get_bounding_client_rect();
        let style = style_of(&control);
        let side = |name: &str| {
            px(&css(&style, &format!("border-{name}-width"))) + px(&css(&style, &format!("padding-{name}")))
        };
        let (start, end) =
            if vertical { (side("top"), side("bottom")) } else { (side("inline-start"), side("inline-end")) };
        let length = if vertical { bounds.height() } else { bounds.width() } - start - end - inset * 2.0;
        let along = if vertical { bounds.bottom() - (y - offset) - end } else { x - offset - bounds.left() - start };
        let part = clamp((along - inset) / length, 0.0, 1.0);
        let value = clamp(scale.to_step((scale.max - scale.min) * part + scale.min), scale.min, scale.max);
        if !self.range.get_untracked() {
            return Some(vec![value]);
        }
        let latest = self.press.with_value(|press| press.latest.clone());
        Some(scale.push(&latest, thumb.filter(|thumb| *thumb < latest.len())?, value))
    }

    fn start(self, (x, y): (f64, f64)) {
        let values = self.values.get_untracked();
        let vertical = self.vertical.get_untracked();
        let pressed = self.press.with_value(|press| press.thumb);
        let closest = match pressed.filter(|thumb| *thumb < values.len()) {
            // Les poignées empilées au maximum : la première, seule à pouvoir reculer.
            Some(thumb) => {
                let max = self.scale.get_untracked().max;
                let mut first = thumb;
                while values[thumb] == max && first > 0 && values[first - 1] == max {
                    first -= 1;
                }
                Some(first)
            }
            None => {
                let mut best: Option<(usize, f64)> = None;
                for (index, slot) in self.thumbs.with_value(|all| {
                    let mut all = all.clone();
                    all.sort_by_key(|(index, _)| *index);
                    all
                }) {
                    let Some(el) = slot.peek() else { continue };
                    let middle = middle(&el, vertical);
                    let distance = (if vertical { y } else { x } - middle).abs();
                    if best.is_none_or(|(_, least)| distance <= least) {
                        best = Some((index, distance));
                    }
                }
                best.map(|(index, _)| index)
            }
        };
        let size = closest.and_then(|index| self.thumb(index)).map(|el| {
            let bounds = el.get_bounding_client_rect();
            if vertical { bounds.height() } else { bounds.width() }
        });
        self.press.update_value(|press| {
            press.latest = values;
            if closest.is_some() {
                press.thumb = closest;
            }
            if let Some(size) = size {
                press.inset = size / 2.0;
            }
        });
    }

    fn apply(self, next: Vec<f64>) {
        self.set(next.clone());
        self.press.update_value(|press| press.latest = next);
    }

    /// Poignée que le geste déplace.
    fn held(self) -> Option<usize> {
        if self.range.get_untracked() { self.press.with_value(|press| press.thumb) } else { Some(0) }
    }

    fn focus(self, index: Option<usize>) {
        if let Some(input) = index.and_then(|index| self.thumb(index)).and_then(|thumb| range_of(&thumb)) {
            focus_visibly(&input, false);
        }
    }

    fn moved(self, ev: &Event) {
        let Some(point) = self.point(ev) else { return };
        self.press.update_value(|press| press.moves += 1);
        // Un autre élément a pu recevoir le relâchement à notre place.
        if ev.type_() == "pointermove" && ev.dyn_ref::<PointerEvent>().is_some_and(|ev| ev.buttons() == 0) {
            return self.end(ev);
        }
        let Some(next) = self.at(point) else { return };
        if self.scale.get_untracked().allows(&next) {
            if !self.dragging.get_untracked() && self.press.with_value(|press| press.moves > 2) {
                self.dragging.set(true);
            }
            self.apply(next);
        }
    }

    fn end(self, ev: &Event) {
        self.activate(-1);
        self.dragging.set(false);
        self.press.update_value(|press| press.offset = None);
        if let Some(value) = self.point(ev).and_then(|point| self.at(point)) {
            self.commit(value);
        }
        if let (Some(ev), Some(control)) = (ev.dyn_ref::<PointerEvent>(), self.control.peek())
            && control.has_pointer_capture(ev.pointer_id())
        {
            let _ = control.release_pointer_capture(ev.pointer_id());
        }
        self.press.update_value(|press| {
            press.thumb = None;
            press.touch = None;
        });
        self.stop();
    }

    fn stop(self) {
        // Retirés au prochain tour : l'un d'eux peut être en train de s'exécuter.
        if let Some(listeners) = self.moving.try_update_value(std::mem::take).filter(|all| !all.is_empty()) {
            microtask(move || drop(listeners));
        }
    }

    fn follow(self, moves: &'static str, ends: &'static str) {
        self.press.update_value(|press| press.moves = 0);
        let document = document();
        self.moving.update_value(|all| {
            all.retain(|listener| !listener.is(moves) && !listener.is(ends));
            all.push(SendWrapper::new(listen(&document, moves, false, move |ev: Event| self.moved(&ev))));
            all.push(SendWrapper::new(listen(&document, ends, false, move |ev: Event| self.end(&ev))));
        });
    }

    fn pressed(self, ev: &PointerEvent) {
        let Some(control) = self.control.peek() else { return };
        if self.disabled.get_untracked() || ev.default_prevented() || ev.button() != 0 {
            return;
        }
        if let Some(point) = self.point(ev) {
            self.start(point);
            let Some(next) = self.at(point) else { return };
            let index = self.held();
            let thumb = index.and_then(|index| self.thumb(index));
            if contains(thumb.as_ref(), node_of(active_element().map(Into::into)).as_ref()) {
                ev.prevent_default();
            } else {
                self.cancel_frame();
                let frame = request_animation_frame_with_handle(move || self.focus(index)).ok();
                self.frame.set_value(frame);
            }
            self.dragging.set(true);
            if self.press.with_value(|press| press.offset.is_none()) {
                self.apply(next);
            }
        }
        if ev.pointer_id() != 0 {
            let _ = control.set_pointer_capture(ev.pointer_id());
        }
        self.follow("pointermove", "pointerup");
    }

    fn touched(self, ev: &TouchEvent) {
        if self.disabled.get_untracked() {
            return;
        }
        if let Some(touch) = ev.changed_touches().get(0) {
            self.press.update_value(|press| press.touch = Some(touch.identifier()));
        }
        if let Some(point) = self.point(ev) {
            self.start(point);
            let Some(next) = self.at(point) else { return };
            self.focus(self.held());
            self.apply(next);
        }
        self.follow("touchmove", "touchend");
    }

    fn cancel_frame(self) {
        if let Some(frame) = self.frame.try_update_value(Option::take).flatten() {
            frame.cancel();
        }
    }
}

fn range_of(thumb: &HtmlElement) -> Option<HtmlInputElement> {
    thumb.query_selector("input[type=\"range\"]").ok().flatten()?.dyn_into().ok()
}

fn middle(el: &HtmlElement, vertical: bool) -> f64 {
    let bounds = el.get_bounding_client_rect();
    if vertical { (bounds.top() + bounds.bottom()) / 2.0 } else { (bounds.left() + bounds.right()) / 2.0 }
}

/// Curseur à une ou plusieurs poignées.
#[component]
pub fn Slider(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// Valeurs imposées, une par poignée. Sans cette prop, le curseur gère ses valeurs lui-même.
    #[prop(into, optional)]
    value: MaybeProp<Vec<f64>>,
    /// Valeurs de départ, une par poignée.
    #[prop(into, optional)]
    default_value: Option<SliderValue>,
    /// Appelé à chaque changement, y compris pendant le geste.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Vec<f64>>>,
    /// Appelé une fois le geste ou la frappe terminés.
    #[prop(into, optional)]
    on_value_committed: Option<Callback<Vec<f64>>>,
    #[prop(into, default = 0.0.into())] min: Signal<f64>,
    #[prop(into, default = 100.0.into())] max: Signal<f64>,
    #[prop(into, default = 1.0.into())] step: Signal<f64>,
    /// Pas des touches Page précédente et Page suivante, et des flèches avec Majuscule.
    #[prop(default = 10.0)]
    large_step: f64,
    /// Nombre minimal de pas entre deux poignées.
    #[prop(default = 0)]
    min_steps_between_values: u32,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant de l'élément qui nomme le curseur.
    #[prop(into, optional)]
    labelled_by: MaybeProp<String>,
) -> impl IntoView {
    let single = value.get_untracked().is_none() && !matches!(default_value, Some(SliderValue::Thumbs(_)));
    let start = match default_value {
        Some(SliderValue::Single(value)) => vec![value],
        Some(SliderValue::Thumbs(values)) => values,
        None => vec![min.get_untracked()],
    };
    let count = if single { 2 } else { start.len() };
    let count = Memo::new(move |_| value.with(|value| value.as_ref().map_or(count, Vec::len)));
    let state = Controlled::new(move || value.get(), start, on_value_change);
    let scale = Signal::derive(move || Scale {
        min: min.get(),
        max: max.get(),
        step: step.get(),
        min_steps: f64::from(min_steps_between_values),
    });
    let values = Memo::new(move |_| {
        let mut values = state.get();
        if single {
            let scale = scale.get();
            values.iter_mut().for_each(|value| *value = clamp(*value, scale.min, scale.max));
        }
        values.sort_by(f64::total_cmp);
        values
    });
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let id = auto_id(id);
    let axis = move || orientation.get().unwrap_or_default().as_str();
    let context = SliderContext {
        state,
        values,
        range: Signal::derive(move || values.with(|values| values.len() > 1)),
        scale,
        large_step,
        vertical: Signal::derive(move || orientation.get() == Some(Orientation::Vertical)),
        disabled,
        name,
        label: labelled_by,
        on_commit: on_value_committed,
        live: live(),
        dragging: RwSignal::new(false),
        active: RwSignal::new(-1),
        last_used: RwSignal::new(-1),
        ends: RwSignal::new((None, None)),
        control: Slot::new(),
        thumbs: StoredValue::new(Vec::new()),
        press: StoredValue::new(Press::default()),
        moving: StoredValue::new(Vec::new()),
        frame: StoredValue::new(None),
    };
    Effect::new(move |_| {
        if disabled.get() {
            context.stop();
            context.activate(-1);
            let active = active_element();
            if contains(context.control.peek().as_ref(), node_of(active.clone().map(Into::into)).as_ref())
                && let Some(active) = active
            {
                let _ = active.blur();
            }
        }
    });
    Effect::new(move |_| {
        if let Some(control) = context.control.get() {
            let listener =
                crate::overlay::dom::listen_touch(&control, "touchstart", true, move |ev| context.touched(&ev));
            crate::overlay::dom::hold(listener);
        }
    });
    on_cleanup(move || {
        context.cancel_frame();
        context.stop();
    });

    let dragging = move || flag(context.dragging.get());
    let off = move || flag(disabled.get());
    let bar = move || {
        let (vertical, range, (from, to)) = (context.vertical.get(), context.range.get(), context.ends.get());
        let hidden = !context.live.get() || from.is_none() || range && to.is_none();
        let (edge, length, cross) =
            if vertical { ("bottom", "height", "width") } else { ("inset-inline-start", "width", "height") };
        let shown = if hidden { "visibility:hidden;" } else { "" };
        let position = if vertical { "absolute" } else { "relative" };
        let from = from.unwrap_or(0.0);
        let place = if range {
            let size = to.unwrap_or(0.0) - from;
            format!("--relative-size:{}%;{edge}:var(--start-position);{length}:var(--relative-size)", num(size))
        } else {
            format!("{edge}:0;{length}:var(--start-position)")
        };
        format!("{shown}position:{position};{cross}:inherit;--start-position:{}%;{place}", num(from))
    };
    view! {
        <div
            role="group"
            id=move || id.get()
            aria-labelledby=move || labelled_by.get()
            data-slot="slider"
            data-orientation=axis
            data-dragging=dragging
            data-disabled=off
            class=move || cn!("data-horizontal:w-full data-vertical:h-full", class.get().unwrap_or_default())
        >
            <Provider value=context>
                <div
                    data-base-ui-slider-control=""
                    data-orientation=axis
                    data-dragging=dragging
                    data-disabled=off
                    class="cn-slider relative flex w-full touch-none items-center select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:w-auto data-vertical:flex-col"
                    on:pointerdown=move |ev| context.pressed(&ev)
                    {..context.control.capture()}
                >
                    <div
                        data-slot="slider-track"
                        data-orientation=axis
                        data-dragging=dragging
                        data-disabled=off
                        style="position:relative"
                        class="cn-slider-track relative grow overflow-hidden select-none"
                    >
                        <div
                            data-slot="slider-range"
                            data-base-ui-slider-indicator=""
                            data-orientation=axis
                            data-dragging=dragging
                            data-disabled=off
                            style=bar
                            class="cn-slider-range select-none data-horizontal:h-full data-vertical:w-full"
                        />
                    </div>
                    {move || (0..count.get()).map(|place| view! { <Thumb place /> }).collect_view()}
                </div>
            </Provider>
        </div>
    }
}

/// Poignée, et le champ natif qui la rend accessible.
#[component]
fn Thumb(place: usize) -> impl IntoView {
    let slider = expect_context::<SliderContext>();
    let slot = Slot::new();
    let (id, input_id) = (auto_id(MaybeProp::default()), auto_id(MaybeProp::default()));
    slider.thumbs.update_value(|all| all.push((place, slot)));
    on_cleanup(move || {
        slider.thumbs.try_update_value(|all| all.retain(|(_, other)| *other != slot));
    });
    // Le HTML du serveur ne sait pas encore à quelle place se trouve une poignée parmi d'autres.
    let index = Signal::derive(move || match (slider.range.get(), slider.live.get()) {
        (false, _) => 0,
        (true, true) => place as i32,
        (true, false) => -1,
    });
    let place = move || if slider.range.get_untracked() { place } else { 0 };
    let value = move || usize::try_from(index.get()).ok().and_then(|i| slider.values.with(|all| all.get(i).copied()));
    let percent = Memo::new(move |_| value().map(|value| slider.scale.get().percent(value)));
    let position = RwSignal::new(None::<f64>);

    let measure = move || {
        let (Some(control), Some(thumb)) = (slider.control.peek(), slot.peek()) else { return };
        let (control, thumb) = (control.get_bounding_client_rect(), thumb.get_bounding_client_rect());
        let (length, own) = if slider.vertical.get_untracked() {
            (control.height(), thumb.height())
        } else {
            (control.width(), thumb.width())
        };
        let next = percent
            .try_get_untracked()
            .flatten()
            .map(|percent| (own / 2.0 + (length - own) * percent / 100.0) / length * 100.0)
            .filter(|next| next.is_finite());
        position.set(next);
        let last = slider.values.with_untracked(Vec::len).saturating_sub(1);
        match place() {
            0 => slider.ends.update(|ends| ends.0 = next),
            i if i == last => slider.ends.update(|ends| ends.1 = next),
            _ => {}
        }
    };
    Effect::new(move |_| {
        let (Some(control), Some(thumb)) = (slider.control.get(), slot.get()) else { return };
        observe_size(&control, measure);
        observe_size(&thumb, measure);
    });
    Effect::new(move |_| {
        percent.track();
        slot.get();
        slider.vertical.track();
        measure();
    });

    let style = move || {
        let vertical = slider.vertical.get();
        let position = position.get();
        let shown = if !slider.live.get() || position.is_none() { "visibility:hidden;" } else { "" };
        let place = if vertical {
            "bottom:var(--position);left:50%;translate:-50% 50%"
        } else {
            "inset-inline-start:var(--position);top:50%;translate:-50% -50%"
        };
        let (index, active, last) = (index.get(), slider.active.get(), slider.last_used.get());
        let layer = match slider.range.get() {
            true if active == index => ";z-index:2",
            true if last >= 0 && last == index => ";z-index:1",
            false if active == index => ";z-index:1",
            _ => "",
        };
        format!("--position:{}%;{shown}position:absolute;{place}{layer}", num(position.unwrap_or(0.0)))
    };
    let spoken = move || {
        let value = value()?;
        (slider.values.with(Vec::len) == 2).then(|| {
            let end = if index.get() == 0 { "start" } else { "end" };
            format!("{} {end} range", NumberFormat::default().write(Some(value), None))
        })
    };
    let restoring = StoredValue::new(false);
    let on_key = move |ev: KeyboardEvent| {
        let scale = slider.scale.get_untracked();
        let values = slider.values.get_untracked();
        let index = place();
        let Some(current) = values.get(index).copied() else { return };
        let rounded = scale.to_step(current);
        let by = |amount: f64, up: bool| {
            let places = decimals(rounded).max(decimals(amount)).max(decimals(scale.min));
            let next = if up { rounded + amount } else { rounded - amount };
            clamp(fixed(next, places), scale.min, scale.max)
        };
        let small = if ev.shift_key() { slider.large_step } else { scale.step };
        let range = slider.range.get_untracked();
        let key = ev.key();
        if key.starts_with("Arrow") || matches!(key.as_str(), "Home" | "End") {
            ev.stop_propagation();
        }
        let next = match key.as_str() {
            "ArrowUp" | "ArrowRight" => by(small, true),
            "ArrowDown" | "ArrowLeft" => by(small, false),
            "PageUp" => by(slider.large_step, true),
            "PageDown" => by(slider.large_step, false),
            "End" => values.get(index + 1).filter(|_| range).map_or(scale.max, |next| next - scale.gap()),
            "Home" => index
                .checked_sub(1)
                .and_then(|before| values.get(before))
                .filter(|_| range)
                .map_or(scale.min, |before| before + scale.gap()),
            _ => return,
        };
        if let Some(input) = slot.peek().and_then(|thumb| range_of(&thumb)) {
            // La frappe rend visible un focus donné par le pointeur.
            if !input.matches(":focus-visible").unwrap_or(true) {
                restoring.set_value(true);
                let _ = input.blur();
                focus_visibly(&input, true);
            }
        }
        slider.input(next, index);
        ev.prevent_default();
    };
    let shown = move || value().map(num).unwrap_or_default();
    view! {
        <div
            id=move || id.get()
            data-slot="slider-thumb"
            data-index=move || index.get()
            data-orientation=move || if slider.vertical.get() { "vertical" } else { "horizontal" }
            data-dragging=move || flag(slider.dragging.get())
            data-disabled=move || flag(slider.disabled.get())
            style=style
            class="cn-slider-thumb block shrink-0 select-none disabled:pointer-events-none disabled:opacity-50"
            on:pointerdown=move |ev| {
                let Some(thumb) = slot.peek() else { return };
                let vertical = slider.vertical.get_untracked();
                let at = f64::from(if vertical { ev.client_y() } else { ev.client_x() });
                let offset = at - middle(&thumb, vertical);
                slider
                    .press
                    .update_value(|press| {
                        press.thumb = Some(place());
                        press.offset = Some(offset);
                    });
            }
            {..slot.capture()}
        >
            <input
                type="range"
                id=move || input_id.get()
                max=move || num(slider.scale.get().max)
                min=move || num(slider.scale.get().min)
                step=move || num(slider.scale.get().step)
                name=move || slider.name.get()
                disabled=move || slider.disabled.get()
                aria-orientation=move || if slider.vertical.get() { "vertical" } else { "horizontal" }
                aria-labelledby=move || slider.label.get()
                aria-valuenow=move || value().map(num)
                aria-valuetext=spoken
                style=move || {
                    if slider.vertical.get() { format!("{INPUT};writing-mode:vertical-lr") } else { INPUT.to_string() }
                }
                value=shown
                prop:value=shown
                on:input=move |ev| {
                    let input = event_target::<HtmlInputElement>(&ev);
                    slider.input(input.value_as_number(), place());
                    input.set_value(&untrack(shown));
                }
                on:focus=move |ev| {
                    if restoring.try_update_value(std::mem::take) == Some(true) {
                        ev.stop_propagation();
                    }
                    slider.activate(place() as i32);
                }
                on:blur=move |ev| {
                    // Absent quand le curseur quitte la page avec le focus.
                    match restoring.try_get_value() {
                        Some(true) => ev.stop_propagation(),
                        Some(false) => slider.activate(-1),
                        None => {}
                    }
                }
                on:keydown=on_key
            />
            {move || {
                let last = slider.values.with(Vec::len) as i32 - 1;
                let server = cfg!(feature = "ssr") || cfg!(feature = "hydrate");
                (server && !slider.live.get() && index.get() == last).then(|| view! { <script inner_html=PREHYDRATION /> })
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCALE: Scale = Scale { min: 0.0, max: 100.0, step: 10.0, min_steps: 0.0 };

    #[test]
    fn poignees_repoussees() {
        assert_eq!(SCALE.push(&[10.0, 40.0, 80.0], 0, 60.0), [60.0, 60.0, 80.0]);
        assert_eq!(SCALE.push(&[10.0, 40.0, 80.0], 2, 0.0), [0.0, 0.0, 0.0]);
        let spaced = Scale { min_steps: 1.0, ..SCALE };
        assert_eq!(spaced.push(&[10.0, 40.0, 80.0], 0, 100.0), [80.0, 90.0, 100.0]);
        assert!(!spaced.allows(&[10.0, 15.0]));
    }

    #[test]
    fn pas_decimaux() {
        let scale = Scale { min: 0.0, max: 1.0, step: 0.1, min_steps: 0.0 };
        assert_eq!(scale.to_step(0.30000000000000004), 0.3);
        assert_eq!(scale.to_step(0.25), 0.3);
        assert_eq!(decimals(0.00000001), 8);
    }
}
