//! Zone de signature. D'après `signature-pad.tsx` de ReUI (MIT).

mod area;
mod export;
mod ink;
mod parts;

pub use area::*;
pub use export::*;
pub use ink::{
    SignaturePadBounds, SignaturePadPoint, SignaturePadStroke, signature_pad_bounds, signature_pad_stroke_path,
};
pub use parts::*;

use crate::behavior::{Controlled, ElementSlot};
use crate::cn;
use crate::overlay::dom;
use ink::same_strokes;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::Blob;

const HISTORY_LIMIT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignaturePadPointerType {
    Mouse,
    Pen,
    Touch,
}

impl SignaturePadPointerType {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "mouse" => Self::Mouse,
            "pen" => Self::Pen,
            "touch" => Self::Touch,
            _ => return None,
        })
    }
}

/// Ce qui règle l'épaisseur du trait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignaturePadSizing {
    /// La pression d'un stylet, la vitesse de la souris et du doigt, dont la pression n'est presque jamais mesurée.
    #[default]
    Auto,
    Pressure,
    Velocity,
}

#[derive(Clone, Default)]
struct History {
    past: Vec<Vec<SignaturePadStroke>>,
    /// Le prochain à rétablir est le dernier.
    future: Vec<Vec<SignaturePadStroke>>,
    /// Valeur à laquelle mène cet historique. Une valeur différente vient d'ailleurs : l'historique ne vaut plus rien.
    present: Vec<SignaturePadStroke>,
}

#[derive(Clone, Copy)]
struct Ctx {
    state: Controlled<Vec<SignaturePadStroke>>,
    strokes: Memo<Vec<SignaturePadStroke>>,
    history: RwSignal<History>,
    /// Nombre de pas à annuler et à rétablir.
    depth: Memo<(usize, usize)>,
    drawing: RwSignal<bool>,
    area: ElementSlot,
    /// Ce que rétablit la réinitialisation du formulaire.
    initial: StoredValue<Vec<SignaturePadStroke>>,
    color: MaybeProp<String>,
    min_width: Signal<f64>,
    max_width: Signal<f64>,
    smoothing: Signal<f64>,
    sizing: Signal<SignaturePadSizing>,
    pointer_types: MaybeProp<Vec<SignaturePadPointerType>>,
    disabled: Signal<bool>,
    read_only: Signal<bool>,
    name: MaybeProp<String>,
    form: MaybeProp<String>,
    required: Signal<bool>,
    format: Signal<SignaturePadFormat>,
    on_stroke_start: Option<Callback<SignaturePadPointerType>>,
    on_stroke_end: Option<Callback<SignaturePadStroke>>,
}

fn ctx() -> Ctx {
    use_context().expect("à placer dans un SignaturePad")
}

impl Ctx {
    fn is_empty(self) -> bool {
        self.strokes.read().is_empty()
    }

    fn interactive(self) -> bool {
        !self.disabled.get() && !self.read_only.get()
    }

    /// L'historique, vidé si la valeur a été changée de l'extérieur.
    fn synced(self) -> History {
        let present = self.strokes.get_untracked();
        let history = self.history.get_untracked();
        if same_strokes(&history.present, &present) { history } else { History { present, ..History::default() } }
    }

    fn store(self, history: History) {
        let next = history.present.clone();
        self.history.set(history);
        self.state.set(next);
    }

    fn commit(self, next: Vec<SignaturePadStroke>) {
        let mut past = self.synced().past;
        past.push(self.strokes.get_untracked());
        let excess = past.len().saturating_sub(HISTORY_LIMIT);
        past.drain(..excess);
        self.store(History { past, future: Vec::new(), present: next });
    }

    fn add(self, stroke: SignaturePadStroke) {
        let mut next = self.strokes.get_untracked();
        next.push(stroke.clone());
        self.commit(next);
        if let Some(on_stroke_end) = self.on_stroke_end {
            on_stroke_end.run(stroke);
        }
    }

    fn clear(self) {
        if !self.strokes.with_untracked(Vec::is_empty) {
            self.commit(Vec::new());
        }
    }

    fn undo(self) {
        let History { mut past, mut future, .. } = self.synced();
        if let Some(present) = past.pop() {
            future.push(self.strokes.get_untracked());
            self.store(History { past, future, present });
        }
    }

    fn redo(self) {
        let History { mut past, mut future, .. } = self.synced();
        if let Some(present) = future.pop() {
            past.push(self.strokes.get_untracked());
            self.store(History { past, future, present });
        }
    }

    fn reset(self) {
        let initial = self.initial.get_value();
        if !same_strokes(&self.strokes.get_untracked(), &initial) {
            self.commit(initial);
        }
    }

    fn focus(self) {
        if let Some(area) = self.area.get() {
            dom::focus(&area, true);
        }
    }

    /// Sans recadrage ni taille, un export prend le cadre de la zone telle qu'elle est affichée.
    fn framed(self, options: &SignaturePadExportOptions) -> SignaturePadExportOptions {
        let mut options = options.clone();
        if let Some(area) = self.area.get().filter(|_| !options.crop) {
            options.width.get_or_insert(f64::from(area.client_width()));
            options.height.get_or_insert(f64::from(area.client_height()));
        }
        options
    }
}

/// Lit et commande une zone de signature.
///
/// Dans un [`SignaturePad`], [`use_signature_pad`] la donne. Pour y accéder d'ailleurs, créer
/// `let api = SignaturePadApi::new();` puis passer `<SignaturePad api=api>` ; tant que la zone n'est pas affichée, elle
/// se lit comme vide et les actions ne font rien.
#[derive(Clone, Copy)]
pub struct SignaturePadApi(RwSignal<Option<Ctx>>);

impl Default for SignaturePadApi {
    fn default() -> Self {
        Self::new()
    }
}

impl SignaturePadApi {
    pub fn new() -> Self {
        Self(RwSignal::new(None))
    }

    fn ctx(self) -> Option<Ctx> {
        self.0.try_get().flatten()
    }

    pub fn strokes(self) -> Vec<SignaturePadStroke> {
        self.ctx().map(|ctx| ctx.strokes.get()).unwrap_or_default()
    }

    pub fn is_empty(self) -> bool {
        self.ctx().is_none_or(Ctx::is_empty)
    }

    /// Vrai pendant qu'un trait est en cours.
    pub fn is_drawing(self) -> bool {
        self.ctx().is_some_and(|ctx| ctx.drawing.get())
    }

    pub fn can_undo(self) -> bool {
        self.ctx().is_some_and(|ctx| ctx.depth.get().0 > 0)
    }

    pub fn can_redo(self) -> bool {
        self.ctx().is_some_and(|ctx| ctx.depth.get().1 > 0)
    }

    pub fn disabled(self) -> bool {
        self.ctx().is_some_and(|ctx| ctx.disabled.get())
    }

    pub fn read_only(self) -> bool {
        self.ctx().is_some_and(|ctx| ctx.read_only.get())
    }

    /// Efface tout. L'action peut être annulée.
    pub fn clear(self) {
        self.act(Ctx::clear);
    }

    pub fn undo(self) {
        self.act(Ctx::undo);
    }

    pub fn redo(self) {
        self.act(Ctx::redo);
    }

    /// Donne le focus à la zone de dessin.
    pub fn focus(self) {
        self.act(Ctx::focus);
    }

    fn act(self, action: impl FnOnce(Ctx)) {
        if let Some(ctx) = untrack(|| self.ctx()) {
            action(ctx);
        }
    }

    fn export<T: Default>(
        self,
        options: &SignaturePadExportOptions,
        write: impl FnOnce(&[SignaturePadStroke], &SignaturePadExportOptions) -> T,
    ) -> T {
        self.ctx().map(|ctx| write(&ctx.strokes.read(), &ctx.framed(options))).unwrap_or_default()
    }

    /// Document SVG complet. Avec `crop: false` et sans taille, les exports prennent le cadre de la zone affichée.
    pub fn to_svg(self, options: &SignaturePadExportOptions) -> String {
        self.export(options, signature_pad_to_svg)
    }

    /// Image sous forme d'URL `data:`. Navigateur seulement.
    pub fn to_data_url(self, options: &SignaturePadExportOptions) -> String {
        self.export(options, signature_pad_to_data_url)
    }

    /// Image sous forme de fichier. Navigateur seulement.
    pub async fn to_blob(self, options: &SignaturePadExportOptions) -> Option<Blob> {
        let ctx = untrack(|| self.ctx())?;
        let (strokes, options) = (ctx.strokes.get_untracked(), ctx.framed(options));
        signature_pad_to_blob(&strokes, &options).await
    }

    /// Un texte par format, vide si la zone l'est.
    pub fn serialize(self, format: SignaturePadFormat, options: &SignaturePadExportOptions) -> String {
        self.export(options, |strokes, options| serialize_signature_pad(strokes, format, options))
    }
}

/// État et actions de la zone, à l'intérieur d'un [`SignaturePad`].
pub fn use_signature_pad() -> SignaturePadApi {
    use_context().expect("à placer dans un SignaturePad")
}

/// Signature à la souris, au doigt ou au stylet.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::*;
/// # fn demo() -> impl IntoView {
/// let strokes = RwSignal::new(Vec::<SignaturePadStroke>::new());
/// view! {
///     <SignaturePad value=strokes on_value_change=move |next| strokes.set(next)>
///         <SignaturePadArea label="Signature du client">
///             <SignaturePadGuide />
///             <SignaturePadPlaceholder>"Signez ici"</SignaturePadPlaceholder>
///             <SignaturePadControls>
///                 <SignaturePadClear label="Effacer" />
///             </SignaturePadControls>
///         </SignaturePadArea>
///     </SignaturePad>
/// }
/// # }
/// ```
#[component]
pub fn SignaturePad(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Traits imposés. Ils sont comparés par leur contenu : une copie de la même valeur garde l'historique, une valeur
    /// différente le vide. Sans cette prop, la zone garde les siens.
    #[prop(into, optional)]
    value: MaybeProp<Vec<SignaturePadStroke>>,
    #[prop(optional)] default_value: Vec<SignaturePadStroke>,
    /// Appelé une fois par trait fini, puis par effacement, annulation et rétablissement ; jamais pendant le geste.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Vec<SignaturePadStroke>>>,
    #[prop(into, optional)] on_stroke_start: Option<Callback<SignaturePadPointerType>>,
    #[prop(into, optional)] on_stroke_end: Option<Callback<SignaturePadStroke>>,
    /// Commande la zone depuis l'extérieur.
    #[prop(optional)]
    api: Option<SignaturePadApi>,
    /// Couleur CSS de l'encre. Sans elle, l'encre suit la couleur du texte, donc le thème.
    #[prop(into, optional)]
    color: MaybeProp<String>,
    /// Diamètre le plus fin, en pixels CSS. Égal à `max_width`, le trait est constant.
    #[prop(into, default = 0.8.into())]
    min_width: Signal<f64>,
    #[prop(into, default = 3.2.into())] max_width: Signal<f64>,
    /// De 0, le geste brut, à 1 : plus c'est haut, plus les courbes sont douces et plus l'encre suit avec retard.
    #[prop(into, default = 0.5.into())]
    smoothing: Signal<f64>,
    #[prop(into, optional)] sizing: Signal<SignaturePadSizing>,
    /// N'accepte que ces pointeurs : `vec![SignaturePadPointerType::Pen]` ignore la main posée sur l'écran.
    #[prop(into, optional)]
    pointer_types: MaybeProp<Vec<SignaturePadPointerType>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] read_only: Signal<bool>,
    /// Envoie la signature avec le formulaire, sous ce nom.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du formulaire, s'il n'entoure pas la zone.
    #[prop(into, optional)]
    form: MaybeProp<String>,
    #[prop(into, optional)] required: Signal<bool>,
    /// Ce que porte le champ du formulaire. `Png` et `Jpeg` redessinent une image à chaque trait.
    #[prop(into, optional)]
    format: Signal<SignaturePadFormat>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let state = Controlled::new(move || value.get(), default_value.clone(), on_value_change);
    let strokes = Memo::new(move |_| state.get());
    let history = RwSignal::new(History { present: strokes.get_untracked(), ..History::default() });
    let depth = Memo::new(move |_| {
        let history = history.read();
        if same_strokes(&history.present, &strokes.read()) {
            (history.past.len(), history.future.len())
        } else {
            (0, 0)
        }
    });
    let ctx = Ctx {
        state,
        strokes,
        history,
        depth,
        drawing: RwSignal::new(false),
        area: ElementSlot::new(),
        initial: StoredValue::new(default_value),
        color,
        min_width,
        max_width,
        smoothing,
        sizing,
        pointer_types,
        disabled,
        read_only,
        name,
        form,
        required,
        format,
        on_stroke_start,
        on_stroke_end,
    };
    let api = api.unwrap_or_default();
    api.0.set(Some(ctx));
    on_cleanup(move || {
        api.0.try_set(None);
    });
    let yes = |on: bool| on.then_some("true");
    view! {
        <Provider value=ctx>
            <Provider value=api>
                <div
                    data-slot="signature-pad"
                    data-empty=move || yes(ctx.is_empty())
                    data-drawing=move || yes(ctx.drawing.get())
                    data-disabled=move || yes(disabled.get())
                    data-readonly=move || yes(read_only.get())
                    class=move || cn!("flex w-full flex-col gap-2", class.get().unwrap_or_default())
                >
                    {children.map(|children| children())}
                </div>
            </Provider>
        </Provider>
    }
}
