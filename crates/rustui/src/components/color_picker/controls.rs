//! Carré, curseurs et roue.

use super::color::{clamp, fixed, js, to_css, to_space, wrap_hue};
use super::{
    ColorPickerChannel, ColorPickerColor, ColorPickerColorSpace, ColorPickerFormat, Ctx, ctx, format_color, present,
    truth,
};
use crate::cn;
use crate::components::misc::Orientation;
use crate::number::to_fixed;
use crate::overlay::dom::{RoundUp, current_of, num, prop};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, HtmlElement, KeyboardEvent, PointerEvent};

/// Damier placé derrière une couleur translucide.
pub(super) const CHECKER: &str =
    "repeating-conic-gradient(var(--color-muted) 0 25%, var(--color-background) 0 50%) 50% / 8px 8px";

/// Les poignées reprennent celle du curseur de shadcn dans chaque style, et son anneau quand leur contrôle a le focus.
const THUMB_CLASS: &str = "pointer-events-none absolute size-(--color-picker-thumb-size) -translate-x-1/2 -translate-y-1/2 border-2 border-white shadow-[0_0_0_1px_rgb(0_0_0/0.12),0_1px_3px_rgb(0_0_0/0.3)] transition-[box-shadow] style-vega:rounded-full style-nova:rounded-full style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-full style-rhea:rounded-full style-sera:rounded-none style-vega:ring-ring/50 style-nova:ring-ring/50 style-maia:ring-ring/50 style-lyra:ring-ring/50 style-mira:ring-ring/30 style-luma:ring-ring/30 style-rhea:ring-ring/30 style-sera:ring-ring/30 style-vega:group-focus-visible/color-picker-control:ring-4 style-nova:group-focus-visible/color-picker-control:ring-3 style-maia:group-focus-visible/color-picker-control:ring-4 style-lyra:group-focus-visible/color-picker-control:ring-1 style-mira:group-focus-visible/color-picker-control:ring-2 style-luma:group-focus-visible/color-picker-control:ring-4 style-rhea:group-focus-visible/color-picker-control:ring-4 style-sera:group-focus-visible/color-picker-control:ring-2 forced-colors:outline-2 forced-colors:outline-solid";
/// Un trait fin au bord garde visibles, sur fond blanc, le coin blanc du carré et le bout clair d'une piste.
const EDGE_CLASS: &str = "after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:inset-ring after:inset-ring-foreground/10";
const CONTROL_CLASS: &str = "group/color-picker-control relative outline-none [--color-picker-thumb-size:calc(var(--spacing)*4)] select-none aria-disabled:pointer-events-none aria-disabled:opacity-50 data-dragging:cursor-grabbing";
const AREA_CLASS: &str = "forced-color-adjust-none h-40 w-full touch-none bg-[linear-gradient(to_top,#000,transparent),linear-gradient(to_right,#fff,transparent)] style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-xl style-rhea:rounded-xl style-sera:rounded-none";
const SLIDER_CLASS: &str = "forced-color-adjust-none data-[orientation=horizontal]:h-3 data-[orientation=horizontal]:min-h-3 data-[orientation=horizontal]:w-full data-[orientation=horizontal]:min-w-0 data-[orientation=horizontal]:touch-pan-y data-[orientation=vertical]:h-40 data-[orientation=vertical]:shrink-0 data-[orientation=vertical]:w-3 data-[orientation=vertical]:touch-pan-x style-vega:rounded-full style-nova:rounded-full style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-full style-rhea:rounded-full style-sera:rounded-none";
const WHEEL_RING_CLASS: &str = "forced-color-adjust-none pointer-events-none absolute inset-0 rounded-full bg-[conic-gradient(#f00,#ff0,#0f0,#0ff,#00f,#f0f,#f00)] mask-[radial-gradient(farthest-side,transparent_calc(100%-var(--color-picker-wheel-thickness)),#000_calc(100%-var(--color-picker-wheel-thickness)+1px))]";

// ------------------------------------------------------------------ composantes

/// Un espace qui n'a pas la composante laisse la place à celui de la composante.
pub(super) fn resolve_space(
    channel: ColorPickerChannel,
    space: Option<ColorPickerColorSpace>,
) -> ColorPickerColorSpace {
    space.filter(|space| space.position(channel).is_some()).unwrap_or(match channel {
        ColorPickerChannel::Hue | ColorPickerChannel::Saturation | ColorPickerChannel::Brightness => {
            ColorPickerColorSpace::Hsv
        }
        ColorPickerChannel::Lightness => ColorPickerColorSpace::Hsl,
        ColorPickerChannel::Chroma => ColorPickerColorSpace::Oklch,
        _ => ColorPickerColorSpace::Rgb,
    })
}

/// Maximum et pas d'une composante.
pub(super) fn channel_range(space: ColorPickerColorSpace, channel: ColorPickerChannel) -> (f64, f64) {
    match channel {
        ColorPickerChannel::Alpha => (1.0, 0.01),
        ColorPickerChannel::Hue => (360.0, 1.0),
        ColorPickerChannel::Chroma => (0.4, 0.004),
        _ if space == ColorPickerColorSpace::Rgb => (255.0, 1.0),
        _ => (100.0, 1.0),
    }
}

pub(super) fn read_channel(color: &ColorPickerColor, space: ColorPickerColorSpace, channel: ColorPickerChannel) -> f64 {
    space.position(channel).map_or(color.alpha, |index| to_space(color, space)[index])
}

pub(super) fn with_channel(
    color: &ColorPickerColor,
    space: ColorPickerColorSpace,
    channel: ColorPickerChannel,
    value: f64,
) -> ColorPickerColor {
    let Some(index) = space.position(channel) else { return color.with_alpha(clamp(value, 0.0, 1.0)) };
    let mut channels = to_space(color, space);
    channels[index] = value;
    ColorPickerColor { space, channels, alpha: color.alpha }
}

/// Texte lu pour une composante : « 210°, blue », « 50% », « 128 ».
fn value_text(ctx: Ctx, space: ColorPickerColorSpace, channel: ColorPickerChannel) -> String {
    let value = read_channel(&ctx.display.get(), space, channel);
    let rounded = |value: f64| num(value.round_ties_up());
    match channel {
        ColorPickerChannel::Alpha => format!("{}%", rounded(value * 100.0)),
        ColorPickerChannel::Chroma => fixed(value, 3),
        ColorPickerChannel::Hue => format!("{}°, {}", rounded(value), ctx.color_name()),
        _ if space == ColorPickerColorSpace::Rgb => rounded(value),
        _ => format!("{}%", rounded(value)),
    }
}

/// Couleurs que traverse une piste : tout le spectre pour la teinte, pour qu'un gris montre où il irait ; ailleurs, assez
/// d'étapes pour suivre OKLCH et la clarté de HSL, qui ne vont pas droit dans sRGB.
fn track_stops(color: &ColorPickerColor, space: ColorPickerColorSpace, channel: ColorPickerChannel) -> Vec<String> {
    use ColorPickerColorSpace::{Hsl, Hsv, Oklch};
    let opaque = color.with_alpha(1.0);
    if channel == ColorPickerChannel::Alpha {
        return vec!["transparent".into(), to_css(&opaque)];
    }
    let hue = channel == ColorPickerChannel::Hue;
    let (base, target) = match (hue, space) {
        (true, Oklch) => {
            let chroma = read_channel(&opaque, Oklch, ColorPickerChannel::Chroma).max(0.12);
            (with_channel(&opaque, Oklch, ColorPickerChannel::Chroma, chroma), Oklch)
        }
        (true, _) => (ColorPickerColor::new(Hsv, [0.0, 100.0, 100.0]), Hsv),
        _ => (opaque, space),
    };
    let last = match space {
        _ if hue || space == Oklch => 12,
        Hsl if channel == ColorPickerChannel::Lightness => 2,
        _ => 1,
    };
    let (max, _) = channel_range(space, channel);
    let stop = |index| with_channel(&base, target, channel, (max * f64::from(index)) / f64::from(last));
    (0..=last).map(|index| format_color(&stop(index), ColorPickerFormat::Rgb)).collect()
}

// ------------------------------------------------------------------ gestes

/// Glissement commun au carré, aux curseurs et à la roue. Le pointeur est capturé : le geste continue hors du contrôle.
#[derive(Clone, Copy)]
struct Drag {
    ctx: Ctx,
    pointer: StoredValue<Option<i32>>,
    dragging: RwSignal<bool>,
}

impl Drag {
    fn new(ctx: Ctx) -> Self {
        Self { ctx, pointer: StoredValue::new(None), dragging: RwSignal::new(false) }
    }

    fn down(self, ev: &PointerEvent, update: impl Fn(&PointerEvent, &HtmlElement)) {
        let Some(el) = current_of(ev).filter(|_| ev.button() == 0 && self.ctx.can_edit()) else { return };
        self.pointer.set_value(Some(ev.pointer_id()));
        let _ = el.set_pointer_capture(ev.pointer_id());
        self.dragging.set(true);
        self.ctx.start();
        update(ev, &el);
    }

    fn moved(self, ev: &PointerEvent, update: impl Fn(&PointerEvent, &HtmlElement)) {
        if self.pointer.get_value() == Some(ev.pointer_id())
            && let Some(el) = current_of(ev)
        {
            update(ev, &el);
        }
    }

    fn end(self, ev: &PointerEvent) {
        if self.pointer.get_value() == Some(ev.pointer_id()) {
            self.pointer.set_value(None);
            self.dragging.set(false);
            self.ctx.end();
        }
    }
}

/// Position du pointeur dans la page, avec ses décimales.
fn point(ev: &PointerEvent) -> (f64, f64) {
    let read = |name: &str| prop(ev, name).as_f64().unwrap_or_default();
    (read("clientX"), read("clientY"))
}

/// Place du pointeur, de 0 à 1, sur une course plus courte de `inset` pixels que l'élément : une poignée reste dans sa piste.
fn pointer_ratio(ev: &PointerEvent, el: &HtmlElement, inset: f64) -> (f64, f64) {
    let rect = el.get_bounding_client_rect();
    let (x, y) = point(ev);
    let ratio = |offset: f64, size: f64| {
        if size > inset { clamp((offset - inset / 2.0) / (size - inset), 0.0, 1.0) } else { 0.0 }
    };
    (ratio(x - rect.left(), rect.width()), ratio(y - rect.top(), rect.height()))
}

fn center(rect: &DomRect) -> (f64, f64) {
    (rect.left() + rect.width() / 2.0, rect.top() + rect.height() / 2.0)
}

/// Les flèches avancent d'un pas, de dix avec Maj ; Page de dix ; Début et Fin vont aux bouts.
fn key_delta(ev: &KeyboardEvent, step: f64) -> Option<f64> {
    let size = if ev.shift_key() { step * 10.0 } else { step };
    Some(match ev.key().as_str() {
        "ArrowUp" | "ArrowRight" => size,
        "ArrowDown" | "ArrowLeft" => -size,
        "PageUp" => step * 10.0,
        "PageDown" => -step * 10.0,
        "Home" => f64::NEG_INFINITY,
        "End" => f64::INFINITY,
        _ => return None,
    })
}

impl Ctx {
    /// Déplacement demandé au clavier sur un contrôle, si la touche en est un.
    fn key_step(self, ev: &KeyboardEvent, step: f64) -> Option<f64> {
        if ev.default_prevented() || self.copy_on_shortcut(ev) || !self.can_edit() {
            return None;
        }
        let delta = key_delta(ev, step)?;
        ev.prevent_default();
        Some(delta)
    }
}

pub(super) fn snap(value: f64, step: f64) -> f64 {
    let nearest = (value / step).round_ties_up() * step;
    if nearest.is_finite() { to_fixed(nearest, 4).parse().unwrap_or(nearest) } else { value }
}

// ------------------------------------------------------------------ carré

/// Carré de saturation et de luminosité, à la teinte en cours.
///
/// C'est un seul curseur pour les outils d'assistance : son texte donne les deux composantes et le nom de la couleur. Les
/// flèches le déplacent, de dix avec Maj ; Page change la luminosité.
#[component]
pub fn ColorPickerArea(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let ctx = ctx();
    let drag = Drag::new(ctx);
    let hsv = Memo::new(move |_| to_space(&ctx.display.get(), ColorPickerColorSpace::Hsv));
    let set = move |saturation: f64, brightness: f64| {
        let latest = ctx.latest_color();
        let [hue, ..] = to_space(&latest, ColorPickerColorSpace::Hsv);
        let channels = [hue, clamp(saturation, 0.0, 100.0), clamp(brightness, 0.0, 100.0)];
        ctx.emit(Some(ColorPickerColor { space: ColorPickerColorSpace::Hsv, channels, alpha: latest.alpha }));
    };
    let update = move |ev: &PointerEvent, el: &HtmlElement| {
        let (x, y) = pointer_ratio(ev, el, 0.0);
        set(x * 100.0, (1.0 - y) * 100.0);
    };
    let on_key = move |ev: KeyboardEvent| {
        let Some(delta) = ctx.key_step(&ev, 1.0) else { return };
        let [_, saturation, brightness] = hsv.get_untracked();
        let key = ev.key();
        ctx.start();
        // Seule la composante qui bouge est arrondie.
        if matches!(key.as_str(), "ArrowUp" | "ArrowDown") || key.starts_with("Page") {
            set(saturation, brightness.round_ties_up() + delta);
        } else {
            set(saturation.round_ties_up() + delta, brightness);
        }
        ctx.end();
    };
    let rounded = move |index: usize| num(hsv.get()[index].round_ties_up());
    view! {
        <div
            id=move || ctx.id.get().map(|id| format!("{id}-area"))
            role="slider"
            tabindex=move || if ctx.disabled.get() { "-1" } else { "0" }
            aria-label=ctx.labels().area
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=move || rounded(1)
            aria-valuetext=move || {
                let labels = ctx.labels();
                format!(
                    "{} {}%, {} {}%, {}",
                    labels.saturation,
                    rounded(1),
                    labels.brightness,
                    rounded(2),
                    ctx.color_name(),
                )
            }
            aria-disabled=move || truth(ctx.disabled.get())
            aria-readonly=move || truth(ctx.read_only.get())
            dir="ltr"
            data-slot="color-picker-area"
            data-dragging=move || present(drag.dragging.get())
            class=move || cn!(CONTROL_CLASS, EDGE_CLASS, AREA_CLASS, class.get().unwrap_or_default())
            style=move || format!("background-color:hsl({} 100% 50%)", js(hsv.get()[0]))
            on:keydown=on_key
            on:pointerdown=move |ev| drag.down(&ev, update)
            on:pointermove=move |ev| drag.moved(&ev, update)
            on:pointerup=move |ev| drag.end(&ev)
            on:pointercancel=move |ev| drag.end(&ev)
        >
            <div
                data-slot="color-picker-area-thumb"
                class=THUMB_CLASS
                style=move || {
                    let [_, saturation, brightness] = hsv.get();
                    format!("left:{}%;top:{}%", js(saturation), js(100.0 - brightness))
                }
            />
        </div>
    }
}

// ------------------------------------------------------------------ curseur

/// Point de la course d'un curseur, en retrait d'une demi-poignée à chaque bout.
fn travel(fraction: f64) -> String {
    format!("calc(var(--color-picker-thumb-size) / 2 + (100% - var(--color-picker-thumb-size)) * {})", js(fraction))
}

/// Une composante, sur une piste en dégradé. Une piste verticale va de bas en haut.
#[component]
pub fn ColorPickerSlider(
    #[prop(into, optional)] class: MaybeProp<String>,
    channel: ColorPickerChannel,
    /// Espace de la composante. Par défaut HSB pour la teinte, la saturation et la luminosité, HSL pour la clarté, OKLCH
    /// pour le chroma, RGB pour le rouge, le vert et le bleu.
    #[prop(into, optional)]
    color_space: Option<ColorPickerColorSpace>,
    #[prop(into, default = Orientation::Horizontal.into())] orientation: Signal<Orientation>,
) -> impl IntoView {
    let ctx = ctx();
    let drag = Drag::new(ctx);
    let space = resolve_space(channel, color_space);
    let (max, step) = channel_range(space, channel);
    let precision = if channel == ColorPickerChannel::Chroma { 0.001 } else { step };
    let scale = if channel == ColorPickerChannel::Alpha { 100.0 } else { 1.0 };
    let value = Memo::new(move |_| read_channel(&ctx.display.get(), space, channel));
    let vertical = move || orientation.get() == Orientation::Vertical;
    let set = move |next: f64| {
        let next = clamp(snap(next, precision), 0.0, max);
        ctx.emit(Some(with_channel(&ctx.latest_color(), space, channel, next)));
    };
    let update = move |ev: &PointerEvent, el: &HtmlElement| {
        let vertical = untrack(vertical);
        let thumb = el.last_element_child().and_then(|thumb| thumb.dyn_into::<HtmlElement>().ok());
        let inset = thumb.map_or(0, |thumb| if vertical { thumb.offset_height() } else { thumb.offset_width() });
        let (x, y) = pointer_ratio(ev, el, f64::from(inset));
        set(if vertical { 1.0 - y } else { x } * max);
    };
    let on_key = move |ev: KeyboardEvent| {
        let Some(delta) = ctx.key_step(&ev, step) else { return };
        ctx.start();
        set(snap(value.get_untracked(), step) + delta);
        ctx.end();
    };
    // Les couleurs suivent la course de la poignée : celle qui est sous son centre est la valeur.
    let background = move || {
        let colors = track_stops(&ctx.display.get(), space, channel);
        let last = (colors.len() - 1) as f64;
        let stops: Vec<String> = colors
            .iter()
            .enumerate()
            .map(|(index, color)| format!("{color} {}", travel(index as f64 / last)))
            .collect();
        let side = if vertical() { "to top" } else { "to right" };
        let gradient = format!("linear-gradient({side}, {})", stops.join(", "));
        if channel == ColorPickerChannel::Alpha {
            format!("background:{gradient}, {CHECKER}")
        } else {
            format!("background:{gradient}")
        }
    };
    view! {
        <div
            role="slider"
            tabindex=move || if ctx.disabled.get() { "-1" } else { "0" }
            aria-label=ctx.labels().channel(channel)
            aria-orientation=move || orientation.get().as_str()
            aria-valuemin="0"
            aria-valuemax=num(max * scale)
            aria-valuenow=move || fixed(value.get() * scale, 3)
            aria-valuetext=move || value_text(ctx, space, channel)
            aria-disabled=move || truth(ctx.disabled.get())
            aria-readonly=move || truth(ctx.read_only.get())
            dir="ltr"
            data-slot="color-picker-slider"
            data-channel=channel.as_str()
            data-orientation=move || orientation.get().as_str()
            data-dragging=move || present(drag.dragging.get())
            class=move || cn!(CONTROL_CLASS, EDGE_CLASS, SLIDER_CLASS, class.get().unwrap_or_default())
            style=background
            on:keydown=on_key
            on:pointerdown=move |ev| drag.down(&ev, update)
            on:pointermove=move |ev| drag.moved(&ev, update)
            on:pointerup=move |ev| drag.end(&ev)
            on:pointercancel=move |ev| drag.end(&ev)
        >
            <div
                data-slot="color-picker-slider-thumb"
                class=THUMB_CLASS
                style=move || {
                    let fraction = clamp(value.get(), 0.0, max) / max;
                    if vertical() {
                        format!("left:50%;top:{}", travel(1.0 - fraction))
                    } else {
                        format!("left:{};top:50%", travel(fraction))
                    }
                }
            />
        </div>
    }
}

// ------------------------------------------------------------------ roue

/// Sinus et cosinus du navigateur : ceux de WebAssembly en diffèrent parfois au dernier chiffre.
fn sin_cos(angle: f64) -> (f64, f64) {
    if cfg!(target_arch = "wasm32") { (js_sys::Math::sin(angle), js_sys::Math::cos(angle)) } else { angle.sin_cos() }
}

/// Anneau de teintes, 0 en haut, dans le sens des aiguilles d'une montre.
///
/// Les enfants remplissent le carré inscrit dans son trou : un [`ColorPickerArea`] y donne le sélecteur classique. La
/// variable `--color-picker-wheel-thickness` règle l'épaisseur de l'anneau.
#[component]
pub fn ColorPickerWheel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let drag = Drag::new(ctx);
    let hue = Memo::new(move |_| to_space(&ctx.display.get(), ColorPickerColorSpace::Hsv)[0]);
    let set = move |next: f64| {
        let next = wrap_hue(next.round_ties_up());
        let color = with_channel(&ctx.latest_color(), ColorPickerColorSpace::Hsv, ColorPickerChannel::Hue, next);
        ctx.emit(Some(color));
    };
    let update = move |ev: &PointerEvent, el: &HtmlElement| {
        let ((x, y), (cx, cy)) = (point(ev), center(&el.get_bounding_client_rect()));
        set((x - cx).atan2(cy - y).to_degrees());
    };
    // Seul l'anneau commence un geste. La poignée roule au milieu de sa largeur : le bord du trou s'en déduit.
    let on_ring = |ev: &PointerEvent| {
        let Some(track) = current_of(ev) else { return false };
        let Some(thumb) = track.query_selector("[data-slot=color-picker-wheel-thumb]").ok().flatten() else {
            return true;
        };
        let rect = track.get_bounding_client_rect();
        let (cx, cy) = center(&rect);
        let distance = |(x, y): (f64, f64)| (x - cx).hypot(y - cy);
        let inner = 2.0 * distance(center(&thumb.get_bounding_client_rect())) - rect.width() / 2.0;
        distance(point(ev)) >= inner - 2.0
    };
    let on_key = move |ev: KeyboardEvent| {
        let Some(delta) = ctx.key_step(&ev, 1.0) else { return };
        ctx.start();
        set(match delta {
            f64::INFINITY => 359.0,
            f64::NEG_INFINITY => 0.0,
            delta => hue.get_untracked().round_ties_up() + delta,
        });
        ctx.end();
    };
    view! {
        <div
            data-slot="color-picker-wheel"
            class=move || {
                cn!(
                    "relative size-48 shrink-0 [--color-picker-wheel-thickness:calc(var(--spacing)*5)]",
                    class.get().unwrap_or_default()
                )
            }
        >
            <div
                role="slider"
                tabindex=move || if ctx.disabled.get() { "-1" } else { "0" }
                aria-label=ctx.labels().hue
                aria-valuemin="0"
                aria-valuemax="360"
                aria-valuenow=move || num(hue.get().round_ties_up())
                aria-valuetext=move || value_text(ctx, ColorPickerColorSpace::Hsv, ColorPickerChannel::Hue)
                aria-disabled=move || truth(ctx.disabled.get())
                aria-readonly=move || truth(ctx.read_only.get())
                data-slot="color-picker-wheel-track"
                data-dragging=move || present(drag.dragging.get())
                class=cn!(CONTROL_CLASS, "absolute inset-0 touch-none rounded-full")
                on:keydown=on_key
                on:pointerdown=move |ev| {
                    if on_ring(&ev) {
                        drag.down(&ev, update);
                    }
                }
                on:pointermove=move |ev| drag.moved(&ev, update)
                on:pointerup=move |ev| drag.end(&ev)
                on:pointercancel=move |ev| drag.end(&ev)
            >
                <div class=WHEEL_RING_CLASS />
                <div
                    data-slot="color-picker-wheel-thumb"
                    class=THUMB_CLASS
                    style=move || {
                        const RADIUS: &str = "(50% - var(--color-picker-wheel-thickness) / 2)";
                        let (sin, cos) = sin_cos((hue.get() * std::f64::consts::PI) / 180.0);
                        format!(
                            "left:calc(50% + {RADIUS} * {});top:calc(50% - {RADIUS} * {})",
                            js(sin),
                            js(cos),
                        )
                    }
                />
            </div>
            {children
                .map(|children| {
                    view! {
                        <div class="absolute inset-[calc(50%-(50%-var(--color-picker-wheel-thickness))*0.7071+var(--spacing)*1.5)] flex items-center justify-center">
                            {children()}
                        </div>
                    }
                })}
        </div>
    }
}
