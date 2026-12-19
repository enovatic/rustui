//! Zone de dessin : pointeur, encre, raccourcis et champ de formulaire.

use super::ink::{points_path, round, signature_pad_stroke_path};
use super::{
    Ctx, SignaturePadExportOptions, SignaturePadPoint, SignaturePadPointerType, SignaturePadSizing, SignaturePadStroke,
    ctx, serialize_signature_pad,
};
use crate::behavior::auto_id;
use crate::cn;
use crate::components::picker::on_form_reset;
use crate::overlay::dom::{Frame, Slot, current_of, prop};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{HtmlElement, HtmlInputElement, KeyboardEvent, MouseEvent, PointerEvent};

const AREA_BASE_CLASS: &str = "relative h-40 w-full overflow-hidden border text-foreground outline-none touch-none select-none [-webkit-touch-callout:none] cursor-crosshair data-disabled:cursor-not-allowed data-disabled:opacity-50 data-readonly:cursor-default";

/// Arrondi et anneaux repris du `Textarea` dans chaque style : la zone se lit comme un champ du même genre.
const AREA_STATE_CLASS: &str = "style-vega:focus-visible:border-ring style-vega:focus-visible:ring-ring/50 style-vega:aria-invalid:ring-destructive/20 style-vega:dark:aria-invalid:ring-destructive/40 style-vega:aria-invalid:border-destructive style-vega:dark:aria-invalid:border-destructive/50 style-vega:rounded-md style-vega:transition-[color,box-shadow] style-vega:focus-visible:ring-3 style-vega:aria-invalid:ring-3 style-nova:focus-visible:border-ring style-nova:focus-visible:ring-ring/50 style-nova:aria-invalid:ring-destructive/20 style-nova:dark:aria-invalid:ring-destructive/40 style-nova:aria-invalid:border-destructive style-nova:dark:aria-invalid:border-destructive/50 style-nova:rounded-lg style-nova:transition-colors style-nova:focus-visible:ring-3 style-nova:aria-invalid:ring-3 style-maia:focus-visible:border-ring style-maia:focus-visible:ring-ring/50 style-maia:aria-invalid:ring-destructive/20 style-maia:dark:aria-invalid:ring-destructive/40 style-maia:aria-invalid:border-destructive style-maia:dark:aria-invalid:border-destructive/50 style-maia:rounded-xl style-maia:transition-colors style-maia:focus-visible:ring-[3px] style-maia:aria-invalid:ring-[3px] style-lyra:focus-visible:border-ring style-lyra:focus-visible:ring-ring/50 style-lyra:aria-invalid:ring-destructive/20 style-lyra:dark:aria-invalid:ring-destructive/40 style-lyra:aria-invalid:border-destructive style-lyra:dark:aria-invalid:border-destructive/50 style-lyra:rounded-none style-lyra:transition-colors style-lyra:focus-visible:ring-1 style-lyra:aria-invalid:ring-1 style-mira:focus-visible:border-ring style-mira:focus-visible:ring-ring/30 style-mira:aria-invalid:ring-destructive/20 style-mira:dark:aria-invalid:ring-destructive/40 style-mira:aria-invalid:border-destructive style-mira:dark:aria-invalid:border-destructive/50 style-mira:rounded-md style-mira:transition-colors style-mira:focus-visible:ring-2 style-mira:aria-invalid:ring-2 style-luma:focus-visible:border-ring style-luma:focus-visible:ring-ring/30 style-luma:aria-invalid:ring-destructive/20 style-luma:dark:aria-invalid:ring-destructive/40 style-luma:aria-invalid:border-destructive style-luma:dark:aria-invalid:border-destructive/50 style-luma:rounded-2xl style-luma:transition-[color,box-shadow,background-color] style-luma:focus-visible:ring-3 style-luma:aria-invalid:ring-3 style-rhea:focus-visible:border-ring style-rhea:focus-visible:ring-ring/30 style-rhea:aria-invalid:ring-destructive/20 style-rhea:dark:aria-invalid:ring-destructive/40 style-rhea:aria-invalid:border-destructive style-rhea:dark:aria-invalid:border-destructive/50 style-rhea:rounded-2xl style-rhea:transition-[color,box-shadow] style-rhea:duration-200 style-rhea:focus-visible:ring-3 style-rhea:aria-invalid:ring-3 style-sera:focus-visible:border-b-ring style-sera:aria-invalid:border-b-destructive style-sera:dark:aria-invalid:border-b-destructive/50 style-sera:rounded-none style-sera:transition-[color,border-color]";

/// Apparence de la zone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignaturePadAreaVariant {
    /// Comme un champ de saisie.
    #[default]
    Default,
    /// Surface pleine.
    Muted,
    /// Sans bord ni fond, pour une carte ou un document qui a déjà les siens.
    Ghost,
}

impl SignaturePadAreaVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
            Self::Ghost => "ghost",
        }
    }

    // Séparé des anneaux : une classe propre à un style l'emporte sur une classe simple, `Muted` ne pourrait donc pas
    // recouvrir le fond transparent du champ.
    fn class(self) -> &'static str {
        match self {
            Self::Default => {
                "style-vega:border-input style-vega:bg-transparent style-vega:dark:bg-input/30 style-vega:shadow-xs style-nova:border-input style-nova:bg-transparent style-nova:dark:bg-input/30 style-nova:data-disabled:bg-input/50 style-nova:dark:data-disabled:bg-input/80 style-maia:border-input style-maia:bg-input/30 style-lyra:border-input style-lyra:bg-transparent style-lyra:dark:bg-input/30 style-lyra:data-disabled:bg-input/50 style-lyra:dark:data-disabled:bg-input/80 style-mira:border-input style-mira:bg-input/20 style-mira:dark:bg-input/30 style-luma:border-transparent style-luma:bg-input/50 style-rhea:border-transparent style-rhea:bg-input/50 style-sera:border-transparent style-sera:border-b-input style-sera:bg-transparent"
            }
            Self::Muted => "border-border bg-muted/50",
            Self::Ghost => "border-transparent bg-transparent",
        }
    }
}

// ------------------------------------------------------------------ trait en cours

struct Live {
    pointer: i32,
    kind: SignaturePadPointerType,
    points: Vec<SignaturePadPoint>,
    left: f64,
    top: f64,
    scale_x: f64,
    scale_y: f64,
    time: f64,
    velocity: f64,
    size: f64,
    /// Dernière position réelle : le lissage suit avec retard, et un trait levé en plein mouvement finirait trop court.
    raw: (f64, f64),
}

/// Ce qui règle le trait, lu une fois par événement.
struct Nib {
    min: f64,
    max: f64,
    smoothing: f64,
    sizing: SignaturePadSizing,
}

impl Live {
    fn new(ev: &PointerEvent, area: &HtmlElement, kind: SignaturePadPointerType) -> Self {
        let rect = area.get_bounding_client_rect();
        let (across, down) = (f64::from(area.offset_width()), f64::from(area.offset_height()));
        // L'encre commence à l'intérieur du bord, et un parent transformé, comme un dialogue qui s'ouvre en zoomant,
        // change la taille affichée sans changer les coordonnées.
        let zoom = |shown: f64, real: f64| Some(shown / real).filter(|zoom| *zoom > 0.0).unwrap_or(1.0);
        let scale = |shown: f64, real: f64| if shown > 0.0 { real / shown } else { 1.0 };
        Self {
            pointer: ev.pointer_id(),
            kind,
            points: Vec::new(),
            left: rect.left() + f64::from(area.client_left()) * zoom(rect.width(), across),
            top: rect.top() + f64::from(area.client_top()) * zoom(rect.height(), down),
            scale_x: scale(rect.width(), across),
            scale_y: scale(rect.height(), down),
            time: 0.0,
            velocity: 0.0,
            size: 0.0,
            raw: (0.0, 0.0),
        }
    }

    fn sample(&mut self, sample: &JsValue, nib: &Nib) {
        let read = |name: &str| prop(sample, name).as_f64().unwrap_or_default();
        let time = read("timeStamp");
        let x = (read("clientX") - self.left) * self.scale_x;
        let y = (read("clientY") - self.top) * self.scale_y;
        self.raw = (x, y);
        let &Nib { min, max, smoothing, sizing } = nib;
        let presses = match sizing {
            SignaturePadSizing::Auto => self.kind == SignaturePadPointerType::Pen,
            SignaturePadSizing::Pressure => true,
            SignaturePadSizing::Velocity => false,
        };
        let pressed = presses.then(|| min + (max - min) * read("pressure").min(1.0));
        let Some(&[last_x, last_y, _]) = self.points.last() else {
            // Au repos la main est lente : le trait commence presque à pleine largeur, sans quoi un simple point
            // pèserait trois fois moins que le trait d'à côté.
            self.size = pressed.unwrap_or(min + (max - min) * 0.8);
            self.time = time;
            self.points.push([round(x), round(y), round(self.size)]);
            return;
        };
        // Chaque point ne fait qu'une partie du chemin vers le pointeur.
        let follow = 1.0 - smoothing * 0.85;
        let x = last_x + (x - last_x) * follow;
        let y = last_y + (y - last_y) * follow;
        let distance = (x - last_x).hypot(y - last_y);
        if distance < 0.75 {
            return;
        }
        let speed = distance / (time - self.time).max(1.0);
        self.velocity = self.velocity * 0.3 + speed * 0.7;
        self.time = time;
        let target = pressed.unwrap_or((max / (self.velocity + 1.0)).max(min));
        self.size += (target - self.size) * 0.35;
        self.points.push([round(x), round(y), round(self.size)]);
    }

    /// Points du trait fini, jusqu'à l'endroit où le pointeur s'est levé.
    fn finish(mut self) -> Vec<SignaturePadPoint> {
        if let Some(&[x, y, _]) = self.points.last()
            && (self.raw.0 - x).hypot(self.raw.1 - y) >= 0.5
        {
            self.points.push([round(self.raw.0), round(self.raw.1), round(self.size)]);
        }
        self.points
    }
}

/// Toutes les positions reçues depuis la dernière image : un stylet rapide en donne plusieurs, et les sauter couperait les
/// courbes.
fn samples(ev: &PointerEvent) -> Vec<JsValue> {
    let coalesced = prop(ev, "getCoalescedEvents")
        .dyn_into::<js_sys::Function>()
        .ok()
        .and_then(|read| read.call0(ev).ok())
        .map(|list| js_sys::Array::from(&list).to_vec())
        .unwrap_or_default();
    if coalesced.is_empty() { vec![ev.clone().into()] } else { coalesced }
}

/// Le geste de dessin, de l'appui au relâchement.
#[derive(Clone, Copy)]
struct Pen {
    ctx: Ctx,
    live: StoredValue<Option<Live>>,
    path: NodeRef<leptos::svg::Path>,
    frame: Frame,
}

impl Pen {
    fn nib(self) -> Nib {
        untrack(|| {
            let min = self.ctx.min_width.get();
            Nib {
                min,
                max: self.ctx.max_width.get().max(min),
                smoothing: self.ctx.smoothing.get().clamp(0.0, 1.0),
                sizing: self.ctx.sizing.get(),
            }
        })
    }

    fn draw(self, d: &str) {
        if let Some(path) = self.path.try_get_untracked().flatten() {
            let _ = path.set_attribute("d", d);
        }
    }

    fn paint_soon(self) {
        self.frame.request(move || {
            let d = self.live.try_with_value(|live| live.as_ref().map(|live| points_path(&live.points)));
            self.draw(&d.flatten().unwrap_or_default());
        });
    }

    fn accepts(self, kind: SignaturePadPointerType) -> bool {
        self.ctx.pointer_types.get_untracked().is_none_or(|kinds| kinds.contains(&kind))
    }

    fn down(self, ev: &PointerEvent) {
        let Some(area) = current_of(ev) else { return };
        let Some(kind) = SignaturePadPointerType::parse(&ev.pointer_type()) else { return };
        if ev.default_prevented()
            || !untrack(|| self.ctx.interactive())
            || ev.target() != ev.current_target()
            || !ev.is_primary()
            || (kind == SignaturePadPointerType::Mouse && ev.button() != 0)
            || !self.accepts(kind)
        {
            return;
        }
        // Un stylet qui se pose pendant un trait au doigt : c'était la main posée sur l'écran.
        let busy = self.live.with_value(|live| live.as_ref().map(|live| live.kind));
        if busy.is_some_and(|busy| busy != SignaturePadPointerType::Touch || kind != SignaturePadPointerType::Pen) {
            return;
        }
        // Le navigateur donne lui-même le focus, sans l'anneau du clavier qu'un `focus()` allumerait à chaque trait.
        // Seul un pointeur déjà relâché refuse la capture.
        let _ = area.set_pointer_capture(ev.pointer_id());
        let mut live = Live::new(ev, &area, kind);
        live.sample(ev, &self.nib());
        self.live.set_value(Some(live));
        self.paint_soon();
        self.ctx.drawing.set(true);
        if let Some(on_stroke_start) = self.ctx.on_stroke_start {
            on_stroke_start.run(kind);
        }
    }

    fn holds(self, ev: &PointerEvent) -> bool {
        self.live.with_value(|live| live.as_ref().is_some_and(|live| live.pointer == ev.pointer_id()))
    }

    fn moved(self, ev: &PointerEvent) {
        if !self.holds(ev) {
            return;
        }
        let nib = self.nib();
        self.live.update_value(|live| {
            let Some(live) = live else { return };
            for sample in samples(ev) {
                live.sample(&sample, &nib);
            }
        });
        self.paint_soon();
    }

    /// Termine le trait. `commit` est faux quand le système reprend le pointeur, souvent une main refusée.
    fn end(self, ev: &PointerEvent, commit: bool) {
        if !self.holds(ev) {
            return;
        }
        let Some(live) = self.live.try_update_value(Option::take).flatten() else { return };
        self.frame.cancel();
        // Effacé dans le même événement que l'ajout du trait : l'encre ne clignote pas.
        self.draw("");
        self.ctx.drawing.set(false);
        if commit {
            self.ctx.add(SignaturePadStroke { points: live.finish(), color: self.ctx.color.get_untracked() });
        }
    }
}

/// Ctrl+Z annule ; Ctrl+Maj+Z et Ctrl+Y rétablissent.
fn shortcuts(ctx: Ctx, ev: &KeyboardEvent) {
    if ev.default_prevented() || !untrack(|| ctx.interactive()) || !(ev.meta_key() || ev.ctrl_key()) || ev.alt_key() {
        return;
    }
    let typed = ev.key().to_lowercase();
    // La touche physique quand le clavier n'écrit pas de lettre latine : le raccourci survit au changement de langue.
    let key = match typed.as_bytes() {
        [b'a'..=b'z'] => typed,
        _ => ev.code().trim_start_matches("Key").to_lowercase(),
    };
    let (undo, redo) = ctx.depth.get_untracked();
    match key.as_str() {
        "z" if !ev.shift_key() && undo > 0 => ctx.undo(),
        "z" if ev.shift_key() && redo > 0 => ctx.redo(),
        "y" if redo > 0 => ctx.redo(),
        _ => return,
    }
    ev.prevent_default();
    // Depuis un bouton posé sur la zone, l'action peut désactiver ce bouton : le focus va à la zone.
    if ev.target() != ev.current_target() {
        ctx.focus();
    }
}

// ------------------------------------------------------------------ zone

/// Surface de dessin. Les enfants se posent dessus : repère, invite, boutons.
///
/// Un trait ne commence que sur la zone elle-même : un enfant qui n'est pas un bouton doit porter `pointer-events-none`.
#[component]
pub fn SignaturePadArea(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: Signal<SignaturePadAreaVariant>,
    /// Nom lu par les lecteurs d'écran. Par défaut, « Signature pad ».
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Identifiant du libellé visible, à la place de `label`.
    #[prop(into, optional)]
    labelled_by: MaybeProp<String>,
    /// Identifiant d'un texte d'aide ou d'erreur.
    #[prop(into, optional)]
    described_by: MaybeProp<String>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let pen = Pen { ctx, live: StoredValue::new(None), path: NodeRef::new(), frame: Frame::new() };
    let status_id = auto_id(MaybeProp::default());
    let yes = |on: bool| on.then_some("true");
    let name = move || label.get().or_else(|| labelled_by.get().is_none().then(|| "Signature pad".to_string()));
    let description = move || {
        let ids = [described_by.get(), status_id.get()].into_iter().flatten().collect::<Vec<_>>();
        (!ids.is_empty()).then(|| ids.join(" "))
    };
    let on_context_menu = move |ev: MouseEvent| {
        // Un appui long au doigt ouvre ce menu au milieu d'un trait.
        if pen.live.with_value(Option::is_some) {
            ev.prevent_default();
        }
    };
    view! {
        <div
            {..ctx.area.capture()}
            role="application"
            aria-roledescription="signature pad"
            aria-label=name
            aria-labelledby=move || labelled_by.get()
            aria-disabled=move || yes(ctx.disabled.get())
            aria-invalid=move || yes(invalid.get())
            aria-describedby=description
            tabindex=move || if ctx.interactive() { "0" } else { "-1" }
            data-slot="signature-pad-area"
            data-variant=move || variant.get().as_str()
            data-empty=move || yes(ctx.is_empty())
            data-drawing=move || yes(ctx.drawing.get())
            data-disabled=move || yes(ctx.disabled.get())
            data-readonly=move || yes(ctx.read_only.get())
            class=move || {
                cn!(AREA_BASE_CLASS, AREA_STATE_CLASS, variant.get().class(), class.get().unwrap_or_default())
            }
            on:pointerdown=move |ev| pen.down(&ev)
            on:pointermove=move |ev| pen.moved(&ev)
            on:pointerup=move |ev| pen.end(&ev, true)
            on:pointercancel=move |ev| pen.end(&ev, false)
            on:lostpointercapture=move |ev| pen.end(&ev, true)
            on:keydown=move |ev| shortcuts(ctx, &ev)
            on:contextmenu=on_context_menu
        >
            {children.map(|children| children())}
            // L'encre est invisible aux lecteurs d'écran : son état est dit ici.
            <span id=move || status_id.get() class="sr-only">
                {move || if ctx.is_empty() { "Empty" } else { "Signed" }}
                {move || ctx.read_only.get().then_some(", read only")}
            </span>
            <svg
                data-slot="signature-pad-canvas"
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 size-full overflow-visible"
            >
                <For each=move || 0..ctx.strokes.read().len() key=|index| *index let(index)>
                    <InkStroke index=index />
                </For>
                <path
                    node_ref=pen.path
                    fill=move || ctx.color.get().unwrap_or_else(|| "currentColor".to_string())
                />
            </svg>
            {move || ctx.name.get().is_some().then(|| view! { <FormValue /> })}
        </div>
    }
}

#[component]
fn InkStroke(index: usize) -> impl IntoView {
    let ctx = ctx();
    // Seul un trait changé est redessiné.
    let stroke = Memo::new(move |_| ctx.strokes.read().get(index).cloned().unwrap_or_default());
    view! {
        <path
            data-slot="signature-pad-stroke"
            d=move || stroke.with(signature_pad_stroke_path)
            fill=move || stroke.get().color.unwrap_or_else(|| "currentColor".to_string())
        />
    }
}

/// Champ invisible qui porte la signature dans le formulaire.
#[component]
fn FormValue() -> impl IntoView {
    let ctx = ctx();
    let field = Slot::new();
    // Écrit après coup : une image demande un navigateur, la valeur ne peut donc pas venir du serveur.
    let write = move || {
        if let Some(input) = field.get().and_then(|el| el.dyn_into::<HtmlInputElement>().ok()) {
            let options = SignaturePadExportOptions::default();
            input.set_value(&serialize_signature_pad(&ctx.strokes.read(), ctx.format.get(), &options));
        }
    };
    Effect::new(move |_| write());
    on_form_reset(field, move || {
        ctx.reset();
        untrack(write);
    });
    view! {
        <input
            {..field.capture()}
            type="text"
            name=move || ctx.name.get()
            form=move || ctx.form.get()
            required=move || ctx.required.get()
            disabled=move || ctx.disabled.get()
            value=""
            tabindex="-1"
            aria-hidden="true"
            // Le formulaire donne le focus à un champ refusé : il revient à la zone.
            on:focus=move |_| ctx.focus()
            class="pointer-events-none absolute bottom-0 left-1/2 size-px opacity-0"
        />
    }
}
