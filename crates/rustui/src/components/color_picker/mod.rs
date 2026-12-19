//! Sélecteur de couleurs : d'après `color-picker.tsx` (MIT, Keenthemes Inc).

mod actions;
mod color;
mod controls;
mod fields;
mod labels;
mod parts;
mod swatches;

pub use actions::*;
pub use color::*;
pub use controls::*;
pub use fields::*;
pub use labels::*;
pub use parts::*;
pub use swatches::*;

use super::clipboard::write_text;
use super::picker::{FormField, form_field, on_form_reset};
use super::popover::Popover;
use crate::behavior::{Controlled, ElementSlot, auto_id, flag};
use crate::overlay::dom::{Slot, Timer, hold, listen, target_of};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{self, HtmlElement, HtmlInputElement, KeyboardEvent};

/// Durée pendant laquelle un bouton confirme la copie, en millisecondes.
const CONFIRMATION: f64 = 1500.0;

/// Ce que montrent les contrôles tant que la valeur est vide : du blanc, teinte 0.
const EMPTY_COLOR: ColorPickerColor = ColorPickerColor::new(ColorPickerColorSpace::Hsv, [0.0, 0.0, 100.0]);

type Text = Signal<Option<String>>;

/// Valeur et couleur lue, dans l'espace où elle a été modifiée.
type Held = (Option<String>, Option<ColorPickerColor>);

#[derive(Clone, Copy)]
struct Ctx {
    id: Text,
    state: Controlled<Option<String>>,
    held: RwSignal<Held>,
    /// Couleur choisie, `None` si la valeur est vide.
    color: Memo<Option<ColorPickerColor>>,
    /// Ce que montrent les contrôles : la couleur, ou du blanc.
    display: Memo<ColorPickerColor>,
    format: Signal<ColorPickerFormat>,
    alpha: Signal<bool>,
    labels: StoredValue<ColorPickerLabels>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    invalid: Signal<bool>,
    required: Signal<bool>,
    label: MaybeProp<String>,
    labelled_by: MaybeProp<String>,
    described_by: MaybeProp<String>,
    swatches: Signal<Vec<ColorPickerPreset>>,
    open: Controlled<bool>,
    on_commit: Option<Callback<Option<String>>>,
    /// Dernière valeur émise et sa couleur, pour les gestes qui s'enchaînent avant que la page ne suive.
    latest: StoredValue<(Option<String>, ColorPickerColor)>,
    /// Valeur au début du geste en cours.
    interaction: StoredValue<Option<Option<String>>>,
    /// Déclencheur ou champ : là où va le focus quand le formulaire refuse une valeur vide.
    focus_target: ElementSlot,
    /// Format des champs affichés, s'il y en a.
    fields_format: RwSignal<Option<ColorPickerFormat>>,
    /// Format qui vient d'être copié.
    copied: RwSignal<Option<ColorPickerFormat>>,
    confirmation: Timer,
}

fn ctx() -> Ctx {
    expect_context::<Ctx>()
}

impl Ctx {
    fn raw(self) -> Option<String> {
        self.state.get().filter(|value| !value.is_empty())
    }

    fn labels(self) -> ColorPickerLabels {
        self.labels.get_value()
    }

    /// Nom de la couleur affichée, pour les lecteurs d'écran.
    fn color_name(self) -> String {
        (self.labels().color_name)(&self.display.get())
    }

    /// La valeur, écrite pour être lue : le code hexadécimal est en capitales.
    fn text(self) -> Option<String> {
        let format = self.format.get();
        let text = format_color(&self.color.get()?, format);
        Some(if format == ColorPickerFormat::Hex { text.to_uppercase() } else { text })
    }

    fn editable(self) -> bool {
        !self.disabled.get() && !self.read_only.get()
    }

    fn can_edit(self) -> bool {
        untrack(move || self.editable())
    }

    fn set_open(self, open: bool) {
        if !(open && self.disabled.get_untracked()) {
            self.open.set(open);
        }
    }

    /// Couleur la plus récente, sans attendre que la page soit à jour.
    fn latest_color(self) -> ColorPickerColor {
        self.latest.with_value(|(_, color)| *color)
    }

    fn opaque_if_needed(self, color: ColorPickerColor) -> ColorPickerColor {
        if self.alpha.get_untracked() { color } else { color.with_alpha(1.0) }
    }

    /// Change la valeur au cours d'un geste ; `on_value_commit` attend la fin.
    fn emit(self, next: Option<ColorPickerColor>) {
        if !self.can_edit() {
            return;
        }
        let format = self.format.get_untracked();
        let next = next.map(|color| self.opaque_if_needed(color));
        let value = next.map(|color| format_color(&color, format));
        let previous = self.latest.with_value(|(value, _)| value.clone());
        // La même couleur écrite autrement, `#FF0000` pour `#ff0000`, garde son texte : personne ne l'a changée.
        let canonical = || {
            let color = previous.as_deref().and_then(parse_color)?;
            Some(format_color(&self.opaque_if_needed(color), format))
        };
        let same = value == previous || value == canonical();
        let kept = if same { previous } else { value.clone() };
        self.latest.set_value((kept.clone(), next.unwrap_or(EMPTY_COLOR)));
        self.held.set((kept, next));
        if !same {
            self.state.set(value);
        }
    }

    fn start(self) {
        self.interaction.set_value(Some(self.latest.with_value(|(value, _)| value.clone())));
    }

    fn end(self) {
        let Some(from) = self.interaction.try_update_value(Option::take).flatten() else { return };
        let value = self.latest.with_value(|(value, _)| value.clone());
        if from != value
            && let Some(commit) = self.on_commit
        {
            commit.run(value);
        }
    }

    /// Un geste entier en une fois.
    fn change(self, color: Option<ColorPickerColor>) {
        self.start();
        self.emit(color);
        self.end();
    }

    /// Format à l'écran : celui des champs s'ils sont là, sinon celui de la valeur.
    fn shown_format(self) -> ColorPickerFormat {
        self.fields_format.get().unwrap_or_else(|| self.format.get())
    }

    fn copy(self, format: Option<ColorPickerFormat>) {
        let Some(color) = self.color.get_untracked() else { return };
        let format = format.unwrap_or_else(|| untrack(move || self.shown_format()));
        let text = format_color(&color, format);
        spawn_local(async move {
            // Sans accès au presse-papiers, rien n'est copié : il n'y a rien à confirmer.
            if let Some(Ok(())) = write_text(&text).await {
                self.copied.try_set(Some(format));
                self.confirmation.start(CONFIRMATION, move || {
                    self.copied.try_set(None);
                });
            }
        });
    }

    /// Ctrl+C ou Cmd+C sur un contrôle où rien n'est sélectionné copie la valeur, dans le format à l'écran.
    fn copy_on_shortcut(self, ev: &KeyboardEvent) -> bool {
        let asked = (ev.meta_key() || ev.ctrl_key()) && !ev.alt_key() && !ev.shift_key();
        if !asked || ev.key().to_lowercase() != "c" || self.color.get_untracked().is_none() {
            return false;
        }
        let selected = match target_of(ev).and_then(|target| target.dyn_into::<HtmlInputElement>().ok()) {
            Some(input) => input.selection_start().ok() != input.selection_end().ok(),
            None => window()
                .get_selection()
                .ok()
                .flatten()
                .is_some_and(|selection| !String::from(selection.to_string()).is_empty()),
        };
        if selected {
            return false;
        }
        ev.prevent_default();
        self.copy(None);
        true
    }
}

/// État et actions du sélecteur, rendus par [`use_color_picker`].
#[derive(Clone, Copy)]
pub struct ColorPickerApi(Ctx);

impl ColorPickerApi {
    /// La valeur telle qu'elle est émise.
    pub fn value(self) -> Option<String> {
        self.0.raw()
    }

    pub fn color(self) -> Option<ColorPickerColor> {
        self.0.color.get()
    }

    pub fn format(self) -> ColorPickerFormat {
        self.0.format.get()
    }

    pub fn is_open(self) -> bool {
        self.0.open.get()
    }

    pub fn set_open(self, open: bool) {
        self.0.set_open(open);
    }

    /// Choisit une couleur que [`parse_color`] sait lire. Un texte vide efface la valeur, tout autre texte est ignoré.
    pub fn set_value(self, value: &str) {
        if value.is_empty() {
            self.clear();
        } else if let Some(color) = parse_color(value) {
            self.0.change(Some(color));
        }
    }

    pub fn clear(self) {
        self.0.change(None);
    }
}

/// État et actions du sélecteur, à l'intérieur d'un [`ColorPicker`].
pub fn use_color_picker() -> ColorPickerApi {
    ColorPickerApi(ctx())
}

/// Sélecteur de couleurs.
///
/// Sans enfants, il affiche un bouton et le panneau qui s'ouvre dessous. La valeur est un texte CSS, ou `None` si elle est
/// vide. La racine n'a pas d'élément à elle : `label`, `labelled_by`, `described_by` et `id` vont au bouton ou au champ.
#[component]
pub fn ColorPicker(
    /// Valeur imposée : toute couleur que [`parse_color`] sait lire. Sans cette prop, le sélecteur gère la sienne.
    #[prop(into, optional)]
    value: Option<Signal<Option<String>>>,
    #[prop(into, optional)] default_value: Option<String>,
    /// Prévenu à chaque changement, même pendant un glissement.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Option<String>>>,
    /// Prévenu à la fin d'un geste : glissement relâché, touche, champ ou pastille.
    #[prop(into, optional)]
    on_value_commit: Option<Callback<Option<String>>>,
    /// Écriture de la valeur.
    #[prop(into, default = ColorPickerFormat::Hex.into())]
    format: Signal<ColorPickerFormat>,
    /// Ajoute l'opacité : son curseur, son champ, et sa place dans la valeur.
    #[prop(into, default = false.into())]
    alpha: Signal<bool>,
    /// Pastilles proposées sous le panneau par défaut.
    #[prop(into, optional)]
    swatches: Signal<Vec<ColorPickerPreset>>,
    /// Ouverture imposée. Sans cette prop, le sélecteur gère la sienne.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, default = false.into())] disabled: Signal<bool>,
    #[prop(into, default = false.into())] read_only: Signal<bool>,
    #[prop(into, default = false.into())] invalid: Signal<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du formulaire, s'il n'entoure pas le sélecteur.
    #[prop(into, optional)]
    form: MaybeProp<String>,
    #[prop(into, default = false.into())] required: Signal<bool>,
    /// Identifiant du bouton ou du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] labelled_by: MaybeProp<String>,
    #[prop(into, optional)] described_by: MaybeProp<String>,
    #[prop(default = DEFAULT_COLOR_PICKER_LABELS)] labels: ColorPickerLabels,
    /// Texte du bouton par défaut tant que la valeur est vide.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// Classes du bouton par défaut.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let initial = default_value.filter(|value| !value.is_empty());
    let state = Controlled::new(move || value.map(|value| value.get()), initial.clone(), on_value_change);
    let raw = move || state.get().filter(|value| !value.is_empty());
    let start = untrack(raw);
    let start_color = start.as_deref().and_then(parse_color);
    let held = RwSignal::new((start.clone(), start_color));
    // Une valeur venue du dehors est relue ; celle que le sélecteur a émise garde ses composantes.
    let color = Memo::new(move |_| {
        let raw = raw();
        let read =
            held.with(|(value, color)| if *value == raw { *color } else { raw.as_deref().and_then(parse_color) });
        read.map(|color| if alpha.get() { color } else { color.with_alpha(1.0) })
    });
    let display = Memo::new(move |_| color.get().unwrap_or(EMPTY_COLOR));
    let latest = StoredValue::new((start, display.get_untracked()));
    Effect::new(move |_| {
        let raw = raw();
        if held.with(|(value, _)| *value != raw) {
            held.set((raw.clone(), raw.as_deref().and_then(parse_color)));
        }
        latest.set_value((raw, display.get()));
    });
    let ctx = Ctx {
        id: auto_id(id),
        state,
        held,
        color,
        display,
        format,
        alpha,
        labels: StoredValue::new(labels),
        disabled,
        read_only,
        invalid,
        required,
        label,
        labelled_by,
        described_by,
        swatches,
        open: Controlled::new(move || open.get(), default_open, on_open_change),
        on_commit: on_value_commit,
        latest,
        interaction: StoredValue::new(None),
        focus_target: ElementSlot::new(),
        fields_format: RwSignal::new(None),
        copied: RwSignal::new(None),
        confirmation: Timer::new(),
    };
    let field = Slot::new();
    on_form_reset(field, move || ctx.change(initial.as_deref().and_then(parse_color)));
    let has_field = Memo::new(move |_| name.get().is_some() || required.get());
    let hidden = move || {
        let written = move || ctx.color.get().map(|color| format_color(&color, ctx.format.get())).unwrap_or_default();
        let area = move || {
            let id = format!("{}-area", ctx.id.get_untracked()?);
            document().get_element_by_id(&id)?.dyn_into::<HtmlElement>().ok()
        };
        let target = move || ctx.focus_target.get().filter(|el| el.is_connected()).or_else(area);
        let value = Signal::derive(written);
        let required = Signal::derive(move || required.get() && !read_only.get());
        form_field(field, FormField { data_slot: "color-picker-field", name, form, value, required, disabled }, target)
    };
    view! {
        <Provider value=ctx>
            <Popover
                open=Signal::derive(move || Some(ctx.open.get()))
                on_open_change=move |open| ctx.set_open(open)
            >
                {match children {
                    Some(children) => children(),
                    None => {
                        view! {
                            <ColorPickerTrigger class=class placeholder=placeholder />
                            <ColorPickerContent />
                        }
                            .into_any()
                    }
                }}
            </Popover>
            <span role="status" class="sr-only">
                {move || ctx.copied.get().map(|_| ctx.labels().copied)}
            </span>
            {move || has_field.get().then(hidden)}
        </Provider>
    }
}

/// Tant qu'un champ contient une saisie en cours, Échap rend la valeur et s'arrête là : le panneau ne se ferme pas.
///
/// Le panneau se ferme depuis le document : l'écoute se fait sur la fenêtre, avant lui.
fn revert_on_escape(field: ElementSlot, editing: Signal<bool>, revert: impl Fn() + Copy + 'static) {
    let editing = Memo::new(move |_| editing.get());
    Effect::new(move |_| {
        if !editing.get() {
            return;
        }
        hold(listen(&window(), "keydown", true, move |ev: KeyboardEvent| {
            if ev.key() == "Escape" && field.get().is_some_and(|el| target_of(&ev).as_ref() == Some(el.as_ref())) {
                ev.prevent_default();
                ev.stop_propagation();
                revert();
            }
        }));
    });
}

/// Ce que le navigateur sait peindre et que [`parse_color`] ne lit pas : `color-mix()`, `light-dark()`, couleurs du système.
///
/// Deux parents de couleurs différentes révèlent ce qui hérite (`var()` sans valeur, mot-clé commun à tout CSS).
fn parse_with_browser(text: &str) -> Option<ColorPickerColor> {
    const CSS_WIDE: [&str; 6] = ["inherit", "initial", "unset", "revert", "revert-layer", "currentcolor"];
    if CSS_WIDE.contains(&text.to_lowercase().as_str()) || !crate::overlay::dom::supports("color", text) {
        return None;
    }
    let new_div = || document().create_element("div").ok()?.dyn_into::<HtmlElement>().ok();
    let (parent, probe) = (new_div()?, new_div()?);
    let style =
        |el: &HtmlElement, name: &str, value: &str| drop(web_sys::HtmlElement::style(el).set_property(name, value));
    style(&parent, "display", "none");
    style(&probe, "color", text);
    parent.append_child(&probe).ok()?;
    document().body()?.append_child(&parent).ok()?;
    let seen = |around: &str| {
        style(&parent, "color", around);
        window().get_computed_style(&probe).ok().flatten().and_then(|css| css.get_property_value("color").ok())
    };
    let (first, second) = (seen("rgb(1, 2, 3)"), seen("rgb(4, 5, 6)"));
    parent.remove();
    first.filter(|first| second.as_ref() == Some(first)).as_deref().and_then(parse_color)
}

/// `"true"` quand la condition est vraie, sinon pas d'attribut.
fn truth(on: bool) -> Option<&'static str> {
    on.then_some("true")
}

/// Attribut vide quand la condition est vraie.
fn present(on: bool) -> Option<&'static str> {
    flag(on)
}
