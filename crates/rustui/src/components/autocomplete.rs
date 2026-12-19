//! Champ de texte libre avec des suggestions : d'après `autocomplete.tsx` (MIT, Keenthemes Inc).

use super::combobox::ComboboxItems;
use super::menu_parts::separator;
use super::select::Choices;
use crate::behavior::{Controlled, ElementSlot, VISUALLY_HIDDEN, VISUALLY_HIDDEN_INPUT, Values, auto_id};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::combobox::{
    Combobox as State, ComboboxOptions, Field, Frame, clear, content, input, item, trigger,
};
use crate::overlay::dom::announce;
use crate::overlay::filter;
use crate::overlay::parts::{Place, live, merged};
use crate::overlay::{Align, Side};
use crate::{As, ScrollArea, cn};
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;
use std::sync::Arc;

/// Cherche un texte dans un autre comme le fait [`Autocomplete`] : sans tenir compte des majuscules, des accents ni de la
/// ponctuation. Sert à filtrer soi-même, sur plusieurs champs par exemple.
pub fn autocomplete_contains(text: &str, query: &str) -> bool {
    filter::contains(text, query)
}

#[derive(Clone, Copy)]
struct FormName(Signal<Option<String>>);

/// Champ de texte libre avec des suggestions.
///
/// La valeur est le texte du champ, qui peut ne correspondre à aucune suggestion. La liste s'ouvre à la frappe, aux
/// flèches ou avec [`AutocompleteTrigger`]. Pour imposer un choix de la liste, prendre plutôt
/// [`Combobox`](super::Combobox).
///
/// ```ignore
/// <Autocomplete items=["Feature", "Fix"]>
///     <AutocompleteInput attr:placeholder="Search" />
///     <AutocompleteContent>
///         <AutocompleteEmpty>"No items found."</AutocompleteEmpty>
///         <AutocompleteList>
///             <AutocompleteItem value="Feature">"Feature"</AutocompleteItem>
///             <AutocompleteItem value="Fix">"Fix"</AutocompleteItem>
///         </AutocompleteList>
///     </AutocompleteContent>
/// </Autocomplete>
/// ```
#[component]
pub fn Autocomplete(
    /// Suggestions : une valeur, et le texte à chercher et à écrire dans le champ s'il est différent.
    #[prop(into)]
    items: ComboboxItems,
    /// Texte imposé. Sans cette prop, le champ gère le sien.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: String,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    /// À `false`, toutes les `items` sont proposées : l'appelant les a déjà filtrées.
    #[prop(default = true)]
    filter: bool,
    /// Met la première suggestion en surbrillance pendant la frappe.
    #[prop(optional)]
    auto_highlight: bool,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page tant que la liste est ouverte.
    #[prop(optional)]
    modal: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] read_only: MaybeProp<bool>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du champ.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let on = |prop: MaybeProp<bool>| Signal::derive(move || prop.get().unwrap_or(false));
    let choices = items.signal();
    let all = move || choices.with(|Choices(all)| all.iter().map(|(value, _)| value.clone()).collect());
    let text = Controlled::new(move || value.get(), default_value, on_value_change);
    let state = State::new(ComboboxOptions {
        state: Controlled::new(move || open.get(), default_open, on_open_change),
        chosen: Controlled::new(|| None, Vec::new(), None),
        multiple: false,
        modal,
        inline: false,
        auto_highlight,
        choices,
        on_text: None,
        id,
        disabled: on(disabled),
        read_only: on(read_only),
        required: on(required),
        filtered: (!filter).then(|| Signal::derive(all)),
        chooser: None,
        list_id: None,
        text: Some(text),
        free: true,
        tracked: true,
    });
    // Le champ porte le nom lui-même, sauf s'il est dans la surface, absente du formulaire.
    let live = live();
    let hidden_name = Signal::derive(move || name.get().filter(|_| live.get() && state.inside.get()));
    let name = FormName(Signal::derive(move || name.get().filter(|_| !live.get() || !state.inside.get())));
    view! {
        <Provider value=state>
            <Provider value=name>{children.map(|children| children())}</Provider>
        </Provider>
        <input
            id=move || {
                state.id.get().filter(|_| hidden_name.read().is_none()).map(|id| format!("{id}-hidden-input"))
            }
            name=move || hidden_name.get()
            prop:value=move || text.get()
            value=move || text.get()
            disabled=move || state.disabled.get()
            required=move || state.required.get()
            readonly=move || state.read_only.get()
            style=move || if hidden_name.read().is_some() { VISUALLY_HIDDEN_INPUT } else { VISUALLY_HIDDEN }
            tabindex="-1"
            aria-hidden="true"
            on:focus=move |_| state.take_focus()
            on:change=move |ev| state.fill(&event_target_value(&ev))
        />
    }
}

// ------------------------------------------------------------------ champ et boutons

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutocompleteInputSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl AutocompleteInputSize {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }

    const fn class(self) -> &'static str {
        match self {
            Self::Sm => {
                "h-7 px-2 [&~[data-slot=autocomplete-clear]]:end-1.5 [&~[data-slot=autocomplete-trigger]]:end-1.5"
            }
            Self::Default => {
                "h-8 px-2.5 [&~[data-slot=autocomplete-clear]]:end-1.75 [&~[data-slot=autocomplete-trigger]]:end-1.75"
            }
            Self::Lg => {
                "h-9 px-2.5 [&~[data-slot=autocomplete-clear]]:end-2 [&~[data-slot=autocomplete-trigger]]:end-2"
            }
        }
    }
}

const INPUT_CLASS: &str = "outline-none flex w-full text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 [[readonly]]:bg-muted/80 [[readonly]]:cursor-not-allowed border border-input focus-visible:border-ring aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-4xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-3xl style-rhea:rounded-2xl style-sera:rounded-none bg-transparent dark:bg-input/30 text-sm transition-colors focus-visible:ring-ring/50 focus-visible:ring-3 aria-invalid:ring-3";

/// Champ où taper. Les attributs HTML vont au champ.
#[component]
pub fn AutocompleteInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, default = AutocompleteInputSize::Default.into())] size: Signal<AutocompleteInputSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Affiche un bouton qui efface le texte.
    #[prop(optional)]
    show_clear: bool,
    /// Affiche un bouton qui ouvre la liste, remplacé par celui d'effacement quand il y a du texte.
    #[prop(optional)]
    show_trigger: bool,
) -> impl IntoView {
    let state = expect_context::<State>();
    let FormName(name) = expect_context::<FormName>();
    let field = Field {
        slot: "autocomplete-input",
        class: Signal::derive(move || cn!(INPUT_CLASS, size.get().class(), class.get().unwrap_or_default())),
        id,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        keys: None,
        popup: "listbox",
        shown: MaybeProp::default(),
    };
    let element = ElementSlot::new();
    forward_attrs(element, move |attrs| {
        let input = input(state, field, element, attrs)
            .add_any_attr(custom_attribute("data-size", move || size.get().as_str()))
            .add_any_attr(leptos::attr::name(move || name.get()));
        view! {
            <div class="relative w-full">
                {input} {show_trigger.then(|| view! { <AutocompleteTrigger /> })}
                {show_clear.then(|| view! { <AutocompleteClear /> })}
            </div>
        }
        .into_any()
    })
}

/// Texte du champ, sans élément autour.
#[component]
pub fn AutocompleteValue() -> impl IntoView {
    let state = expect_context::<State>();
    move || state.text.get()
}

/// Bouton qui ouvre la liste, déjà inclus dans [`AutocompleteInput`] avec `show_trigger`.
#[component]
pub fn AutocompleteTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    let class = merged(
        "focus:ring-ring ring-offset-background absolute top-1/2 -translate-y-1/2 cursor-pointer focus:ring-2 focus:ring-offset-2 focus:outline-none disabled:pointer-events-none has-[+[data-slot=autocomplete-clear]]:hidden data-disabled:pointer-events-none",
        class,
    );
    let icon = || view! { <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="size-4 opacity-70" /> }.into_any();
    trigger(
        expect_context::<State>(),
        As::button().slot("autocomplete-trigger").class(class),
        MaybeProp::default(),
        Signal::derive(move || disabled.get().unwrap_or(false)),
        Box::new(icon),
    )
}

/// Bouton qui efface le texte, déjà inclus dans [`AutocompleteInput`] avec `show_clear`.
#[component]
pub fn AutocompleteClear(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    let class = merged(
        "ring-offset-background focus:ring-ring absolute top-1/2 -translate-y-1/2 cursor-pointer opacity-70 transition-opacity hover:opacity-100 focus:ring-2 focus:ring-offset-2 focus:outline-none disabled:pointer-events-none data-disabled:pointer-events-none",
        class,
    );
    let render = move || As::button().slot("autocomplete-clear").class(class);
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let icon = || view! { <Icon icon=lucide::XICON class="size-4" /> }.into_any();
    clear(expect_context::<State>(), render, disabled, Arc::new(icon))
}

// ------------------------------------------------------------------ liste

#[component]
pub fn AutocompleteContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le champ, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Pose un voile sous la liste.
    #[prop(optional)]
    show_backdrop: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let place = Place { side, align, side_offset, align_offset };
    let class = merged(
        "bg-popover text-popover-foreground style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-2xl style-lyra:rounded-none style-mira:rounded-lg style-luma:rounded-3xl style-rhea:rounded-2xl style-sera:rounded-none shadow-md ring-foreground/10 flex max-h-[min(var(--available-height),24rem)] w-(--anchor-width) max-w-(--available-width) origin-(--transform-origin) scroll-pt-2 scroll-pb-2 flex-col overscroll-contain py-0.5 ring-1 transition-[scale,opacity] has-data-starting-style:scale-98 has-data-starting-style:opacity-0 has-data-[side=none]:scale-100 has-data-[side=none]:transition-none",
        class,
    );
    let frame = Frame {
        portal: Some("autocomplete-portal"),
        positioner: Some("autocomplete-positioner"),
        positioner_class: "z-50 outline-none",
        wrapper: Some("relative flex max-h-full"),
        backdrop: show_backdrop.then_some("autocomplete-backdrop"),
    };
    let surface = move || As::div().slot("autocomplete-popup").class(class);
    content(expect_context::<State>(), surface, place, None, frame, children)
}

/// Suggestions, dans une zone défilante. Celles qui ne correspondent pas au texte disparaissent.
#[component]
pub fn AutocompleteList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] scroll_area_class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let class = merged("not-empty:px-1 not-empty:py-1 not-empty:scroll-py-1 in-data-has-overflow-y:me-3", class);
    let render = expect_context::<State>().as_list(As::div().slot("autocomplete-list").class(class));
    let area = merged(
        "size-full min-h-0 has-[[data-slot=autocomplete-list]:empty]:hidden **:data-[slot=scroll-area-viewport]:h-full **:data-[slot=scroll-area-viewport]:overscroll-contain",
        scroll_area_class,
    );
    view! { <ScrollArea class=area>{render.view(Some(children))}</ScrollArea> }
}

/// Suggestion. Sa valeur doit figurer dans les `items` de [`Autocomplete`].
#[component]
pub fn AutocompleteItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let state = expect_context::<State>();
    let wanted = value.clone();
    let shown = Memo::new(move |_| state.matches.with(|matches| matches.contains(&wanted)));
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let class = merged(
        "text-foreground data-highlighted:text-foreground data-highlighted:before:bg-accent gap-1.5 style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-2xl style-rhea:rounded-xl style-sera:rounded-none style-vega:data-highlighted:before:rounded-sm style-nova:data-highlighted:before:rounded-md style-maia:data-highlighted:before:rounded-xl style-lyra:data-highlighted:before:rounded-none style-mira:data-highlighted:before:rounded-md style-luma:data-highlighted:before:rounded-2xl style-rhea:data-highlighted:before:rounded-xl style-sera:data-highlighted:before:rounded-none px-1.5 py-1 text-sm style-vega:[&_svg:not([class*='size-'])]:size-4 style-nova:[&_svg:not([class*='size-'])]:size-4 style-maia:[&_svg:not([class*='size-'])]:size-4 style-lyra:[&_svg:not([class*='size-'])]:size-4 style-mira:[&_svg:not([class*='size-'])]:size-3.5 style-luma:[&_svg:not([class*='size-'])]:size-4 style-sera:[&_svg:not([class*='size-'])]:size-3.5 style-rhea:[&_svg:not([class*='size-'])]:size-4 relative flex cursor-default items-center outline-hidden transition-colors select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:relative data-highlighted:z-0 data-highlighted:before:absolute data-highlighted:before:inset-x-0 data-highlighted:before:inset-y-0 data-highlighted:before:z-[-1] [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([role=img]):not([class*=text-])]:opacity-60",
        class,
    );
    move || {
        shown.get().then(|| {
            let children = children.clone();
            let render = As::div().slot("autocomplete-item").class(class);
            item(state, render, value.clone(), disabled).view(Box::new(move || children()))
        })
    }
}

/// Suggestions alignées sur une même ligne.
#[component]
pub fn AutocompleteRow(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let class = merged("flex items-center gap-2", class);
    view! {
        <div role="row" data-slot="autocomplete-row" class=move || class.get()>
            {children()}
        </div>
    }
}

/// Identifiant du titre d'un groupe.
#[derive(Clone, Copy)]
struct GroupTitle(RwSignal<Option<String>>);

/// Groupe de suggestions. Avec `items`, il disparaît quand aucune des siennes ne correspond au texte.
#[component]
pub fn AutocompleteGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeurs des suggestions du groupe.
    #[prop(into, optional)]
    items: Values,
    children: ChildrenFn,
) -> impl IntoView {
    let state = expect_context::<State>();
    let always = items.0.is_empty();
    let shown = Memo::new(move |_| always || state.matches.with(|all| items.0.iter().any(|value| all.contains(value))));
    move || {
        shown.get().then(|| {
            let (title, children) = (RwSignal::new(None), children.clone());
            view! {
                <div
                    data-slot="autocomplete-group"
                    role="group"
                    aria-labelledby=move || title.get()
                    class=move || class.get()
                >
                    <Provider value=GroupTitle(title)>{children()}</Provider>
                </div>
            }
        })
    }
}

/// Titre d'un groupe.
#[component]
pub fn AutocompleteGroupLabel(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let id = auto_id(MaybeProp::default());
    if let Some(GroupTitle(title)) = use_context::<GroupTitle>() {
        Effect::new(move |_| title.set(id.get()));
    }
    let class = merged("text-muted-foreground px-1.5 py-1 text-xs font-medium", class);
    view! {
        <div data-slot="autocomplete-group-label" id=move || id.get() class=move || class.get()>
            {children()}
        </div>
    }
}

fn announced(slot: &'static str, class: Signal<String>, content: AnyView) -> impl IntoView {
    let zone = ElementSlot::new();
    announce(zone);
    view! {
        <div
            {..zone.capture()}
            data-slot=slot
            role="status"
            aria-live="polite"
            aria-atomic="true"
            class=move || class.get()
        >
            {content}
        </div>
    }
}

/// Message affiché quand aucune suggestion ne correspond.
#[component]
pub fn AutocompleteEmpty(#[prop(into, optional)] class: MaybeProp<String>, children: ChildrenFn) -> impl IntoView {
    let state = expect_context::<State>();
    let empty = Memo::new(move |_| state.matches.with(Vec::is_empty));
    let class = merged("text-muted-foreground px-2 py-1.5 text-sm text-center empty:m-0 empty:p-0", class);
    announced("autocomplete-empty", class, (move || empty.get().then(|| children())).into_any())
}

/// Message annoncé par les lecteurs d'écran : recherche en cours, nombre de résultats, erreur.
#[component]
pub fn AutocompleteStatus(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    announced(
        "autocomplete-status",
        merged("text-muted-foreground px-2 py-1.5 text-sm empty:m-0 empty:p-0", class),
        children().into_any(),
    )
}

#[component]
pub fn AutocompleteSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    separator("autocomplete-separator", merged("bg-border my-1.5 h-px", class))
}
