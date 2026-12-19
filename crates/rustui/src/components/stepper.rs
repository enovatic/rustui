//! Étapes d'un parcours : d'après le composant `stepper` de ReUI (MIT, Keenthemes Inc).

use super::misc::Orientation;
use crate::behavior::{Collection, Controlled, ElementSlot};
use crate::overlay::dom::{hold, listen, observe_size};
use crate::overlay::parts::{Text, mark, truth};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, HtmlElement, KeyboardEvent};
use leptos::{ev, html};

/// État d'une étape, calculé d'après l'étape en cours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepState {
    Active,
    Completed,
    Inactive,
}

impl StepState {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Inactive => "inactive",
        }
    }
}

/// Contenu des pastilles selon l'état de l'étape. Sans entrée pour un état, la pastille garde ses enfants.
#[derive(Clone, Default)]
pub struct StepIndicators {
    active: Option<ViewFn>,
    completed: Option<ViewFn>,
    inactive: Option<ViewFn>,
    loading: Option<ViewFn>,
}

impl StepIndicators {
    /// Étape en cours.
    pub fn active(mut self, view: impl Into<ViewFn>) -> Self {
        self.active = Some(view.into());
        self
    }

    /// Étape terminée.
    pub fn completed(mut self, view: impl Into<ViewFn>) -> Self {
        self.completed = Some(view.into());
        self
    }

    /// Étape à venir.
    pub fn inactive(mut self, view: impl Into<ViewFn>) -> Self {
        self.inactive = Some(view.into());
        self
    }

    /// Étape en cours dont le traitement n'est pas fini.
    pub fn loading(mut self, view: impl Into<ViewFn>) -> Self {
        self.loading = Some(view.into());
        self
    }

    fn pick(&self, state: StepState, loading: bool) -> Option<ViewFn> {
        let own = match state {
            StepState::Active => &self.active,
            StepState::Completed => &self.completed,
            StepState::Inactive => &self.inactive,
        };
        self.loading.clone().filter(|_| loading).or_else(|| own.clone())
    }
}

#[derive(Clone, Copy)]
struct StepperContext {
    active: Controlled<i32>,
    orientation: Signal<Orientation>,
    triggers: Collection,
    indicators: StoredValue<StepIndicators>,
}

#[derive(Clone, Copy)]
struct StepItem {
    step: Signal<i32>,
    state: Memo<StepState>,
    disabled: Signal<bool>,
    loading: Memo<bool>,
}

impl StepItem {
    fn state(self) -> &'static str {
        self.state.get().as_str()
    }
}

/// État de l'étape qui contient le composant appelant : `"active"`, `"completed"` ou `"inactive"`.
pub fn use_step_state() -> Signal<&'static str> {
    let item = expect_context::<StepItem>();
    Signal::derive(move || item.state())
}

/// Garde l'onglet choisi, et celui qui a le focus, dans la partie visible d'une rangée qui défile.
///
/// `row` est l'élément qui défile ; un changement de `current` y ramène l'onglet choisi.
pub fn keep_tab_in_view(row: NodeRef<html::Div>, current: impl Into<Signal<i32>>) {
    let current = current.into();
    Effect::new(move |_| {
        current.track();
        let Some(row) = row.get() else { return };
        let row: HtmlElement = row.unchecked_into();
        let reveal = {
            let row = row.clone();
            move |tab: Option<Element>| {
                let Some(tab) = tab.map(|tab| tab.get_bounding_client_rect()) else { return };
                let bounds = row.get_bounding_client_rect();
                if tab.left() < bounds.left() || tab.right() > bounds.right() {
                    let by = (tab.left() + tab.right() - bounds.left() - bounds.right()) / 2.0;
                    // Le navigateur arrondit lui-même la position : elle passe par la propriété, qui accepte les décimales.
                    let to = f64::from(row.scroll_left()) + by;
                    let _ = js_sys::Reflect::set(&row, &"scrollLeft".into(), &to.into());
                }
            }
        };
        let focused = reveal.clone();
        hold(listen(&row, "focusin", false, move |ev: FocusEvent| {
            let target = ev.target().and_then(|target| target.dyn_into::<Element>().ok());
            focused(target.and_then(|target| target.closest(r#"[role="tab"]"#).ok().flatten()));
        }));
        let tabs = row.clone();
        observe_size(&row, move || reveal(tabs.query_selector(r#"[aria-selected="true"]"#).ok().flatten()));
    });
}

/// Parcours en étapes, numérotées à partir de 1.
#[component]
pub fn Stepper(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Étape en cours. Sans cette prop, le composant la gère lui-même.
    #[prop(into, optional)]
    value: MaybeProp<i32>,
    #[prop(default = 1)] default_value: i32,
    #[prop(into, optional)] on_value_change: Option<Callback<i32>>,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    /// Contenu des pastilles selon l'état de l'étape.
    #[prop(optional)]
    indicators: StepIndicators,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let orientation = Signal::derive(move || orientation.get().unwrap_or_default());
    let context = StepperContext {
        active: Controlled::new(move || value.get(), default_value, on_value_change),
        orientation,
        triggers: Collection::new(),
        indicators: StoredValue::new(indicators),
    };
    view! {
        <div
            role="tablist"
            aria-orientation=move || orientation.get().as_str()
            data-slot="stepper"
            class=move || cn!("w-full", class.get().unwrap_or_default())
            data-orientation=move || orientation.get().as_str()
        >
            <Provider value=context>{children.map(|c| c())}</Provider>
        </div>
    }
}

/// Une étape : son bouton, et le trait qui mène à la suivante.
#[component]
pub fn StepperItem(
    /// Numéro de l'étape.
    #[prop(into)]
    step: Signal<i32>,
    /// Marque l'étape comme terminée, même si elle suit l'étape en cours.
    #[prop(into, optional)]
    completed: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Signale un traitement. Sans effet tant que l'étape n'est pas celle en cours.
    #[prop(into, optional)]
    loading: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let active = expect_context::<StepperContext>().active;
    let state = Memo::new(move |_| {
        let (step, active) = (step.get(), active.get());
        if completed.get().unwrap_or(false) || step < active {
            StepState::Completed
        } else if step == active {
            StepState::Active
        } else {
            StepState::Inactive
        }
    });
    let item = StepItem {
        step,
        state,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        loading: Memo::new(move |_| loading.get().unwrap_or(false) && step.get() == active.get()),
    };
    view! {
        <div
            data-slot="stepper-item"
            class=move || {
                cn!(
                    "group/step flex items-center justify-center not-last:flex-1 group-data-[orientation=horizontal]/stepper-nav:flex-row group-data-[orientation=vertical]/stepper-nav:flex-col",
                    class.get().unwrap_or_default()
                )
            }
            data-state=move || item.state()
            data-loading=move || item.loading.get().then_some("true")
        >
            <Provider value=item>{children.map(|c| c())}</Provider>
        </div>
    }
}

/// Bouton qui mène à l'étape. Les flèches, Début et Fin passent d'une étape à l'autre.
#[component]
pub fn StepperTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre à la place du bouton.
    #[prop(into, optional)]
    render: Option<As>,
    /// Identifiant de l'onglet. Par défaut, `stepper-tab-<numéro>`.
    #[prop(into, optional)]
    id: Option<MaybeProp<String>>,
    /// Identifiant de l'élément que l'onglet commande. Par défaut, `stepper-panel-<numéro>`.
    #[prop(into, optional)]
    controls: Option<MaybeProp<String>>,
    /// Par défaut, la touche Tab n'atteint que l'étape en cours.
    #[prop(into, optional)]
    tabindex: MaybeProp<i32>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<StepperContext>();
    let item = expect_context::<StepItem>();
    let slot = ElementSlot::new();
    let member = context.triggers.join(slot, String::new());
    let selected = move || context.active.get() == item.step.get();
    let named = move |own: Option<MaybeProp<String>>, kind: &'static str| {
        let default = move || Some(format!("stepper-{kind}-{}", item.step.get()));
        Signal::derive(move || own.map_or_else(default, |own| own.get()))
    };
    let choose = move || context.active.set(item.step.get_untracked());
    let on_key = move |ev: KeyboardEvent| {
        let all = context.triggers.elements();
        let from = untrack(|| member.index());
        let around = |by: usize| from.map(|i| (i + by) % all.len());
        let target = match ev.key().as_str() {
            "ArrowRight" | "ArrowDown" => around(1),
            "ArrowLeft" | "ArrowUp" => around(all.len().saturating_sub(1)),
            "Home" => Some(0),
            "End" => all.len().checked_sub(1),
            "Enter" | " " => {
                choose();
                None
            }
            _ => return,
        };
        ev.prevent_default();
        if let Some(el) = target.and_then(|i| all.get(i)) {
            let _ = el.focus();
        }
    };
    let tab = move || Some(tabindex.get().unwrap_or(if selected() { 0 } else { -1 }).to_string());
    let state: Text = Signal::derive(move || Some(item.state().to_string()));
    let native = render.is_none().then(|| "button".to_string());
    render
        .unwrap_or_else(As::button)
        .slot("stepper-trigger")
        .class(Signal::derive(move || {
            cn!(
                "focus-visible:border-ring focus-visible:ring-ring/50 inline-flex cursor-pointer items-center outline-none focus-visible:z-10 focus-visible:ring-3 disabled:pointer-events-none disabled:opacity-60 gap-2.5 rounded-full",
                class.get().unwrap_or_default()
            )
        }))
        .attrs([
            ("type", Signal::stored(native)),
            ("role", Signal::stored(Some("tab".to_string()))),
            ("id", named(id, "tab")),
            ("aria-selected", truth(selected)),
            ("aria-controls", named(controls, "panel")),
            ("tabindex", Signal::derive(tab)),
            ("data-state", state),
            ("data-loading", truth(move || item.loading.get())),
            ("disabled", mark(move || item.disabled.get())),
        ])
        .with(slot.capture())
        .on_click(choose)
        .on(ev::keydown, on_key)
        .view(children)
}

/// Pastille de l'étape.
#[component]
pub fn StepperIndicator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let context = expect_context::<StepperContext>();
    let item = expect_context::<StepItem>();
    let content = move || {
        let own = context.indicators.with_value(|all| all.pick(item.state.get(), item.loading.get()));
        match (own, &children) {
            (Some(view), _) => view.run(),
            (None, Some(children)) => children(),
            (None, None) => ().into_any(),
        }
    };
    view! {
        <div
            data-slot="stepper-indicator"
            data-state=move || item.state()
            class=move || {
                cn!(
                    "border-background bg-accent text-accent-foreground data-[state=completed]:bg-primary data-[state=completed]:text-primary-foreground data-[state=active]:bg-primary data-[state=active]:text-primary-foreground relative flex size-6 shrink-0 items-center justify-center overflow-hidden rounded-full text-xs",
                    class.get().unwrap_or_default()
                )
            }
        >
            <div class="absolute">{content}</div>
        </div>
    }
}

/// Trait entre deux étapes.
#[component]
pub fn StepperSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let item = expect_context::<StepItem>();
    view! {
        <div
            data-slot="stepper-separator"
            data-state=move || item.state()
            class=move || {
                cn!(
                    "bg-muted style-vega:rounded-sm style-nova:rounded-sm style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-sm style-luma:rounded-full style-rhea:rounded-full style-sera:rounded-none m-0.5 group-data-[orientation=horizontal]/stepper-nav:h-0.5 group-data-[orientation=horizontal]/stepper-nav:flex-1 group-data-[orientation=vertical]/stepper-nav:h-12 group-data-[orientation=vertical]/stepper-nav:w-0.5",
                    class.get().unwrap_or_default()
                )
            }
        />
    }
}

#[component]
pub fn StepperTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let item = expect_context::<StepItem>();
    view! {
        <h3
            data-slot="stepper-title"
            data-state=move || item.state()
            class=move || cn!("text-sm leading-none font-medium", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </h3>
    }
}

#[component]
pub fn StepperDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let item = expect_context::<StepItem>();
    view! {
        <div
            data-slot="stepper-description"
            data-state=move || item.state()
            class=move || cn!("text-muted-foreground text-sm", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Rangée, ou colonne, des étapes.
#[component]
pub fn StepperNav(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<StepperContext>();
    view! {
        <nav
            data-slot="stepper-nav"
            data-state=move || context.active.get()
            data-orientation=move || context.orientation.get().as_str()
            class=move || {
                cn!(
                    "group/stepper-nav inline-flex data-[orientation=horizontal]:w-full data-[orientation=horizontal]:flex-row data-[orientation=vertical]:flex-col",
                    class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|c| c())}
        </nav>
    }
}

/// Zone où s'affiche le contenu de l'étape en cours.
#[component]
pub fn StepperPanel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<StepperContext>();
    view! {
        <div
            data-slot="stepper-panel"
            data-state=move || context.active.get()
            class=move || cn!("w-full", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Contenu d'une étape, affiché quand elle est en cours.
#[component]
pub fn StepperContent(
    /// Numéro de l'étape.
    #[prop(into)]
    value: Signal<i32>,
    /// Garde le contenu dans la page, masqué, quand l'étape n'est pas en cours.
    #[prop(optional)]
    force_mount: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<StepperContext>();
    let shown = Memo::new(move |_| context.active.get() == value.get());
    move || {
        (force_mount || shown.get()).then(|| {
            view! {
                <div
                    data-slot="stepper-content"
                    data-state=move || context.active.get()
                    class=move || {
                        let hidden = if shown.get() { "" } else { "hidden" };
                        cn!("w-full", class.get().unwrap_or_default(), hidden)
                    }
                    hidden=move || !shown.get()
                >
                    {children()}
                </div>
            }
        })
    }
}
