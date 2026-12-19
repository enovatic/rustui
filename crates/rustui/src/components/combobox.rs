//! Liste de choix avec recherche.

use super::button::{InputGroupAddon, button_as, input_group_button_as};
use super::generated::{ButtonSize, ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize};
use super::menu_parts::separator;
use super::select::{Choices, IntoChoice, ValueView, serialized};
use crate::behavior::{Controlled, ElementSlot, VISUALLY_HIDDEN, VISUALLY_HIDDEN_INPUT, Values, auto_id};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::combobox::{
    ChipRemoval, Combobox as State, ComboboxOptions, Field, Frame, chip, chips, clear, content, input, item, trigger,
};
use crate::overlay::dom::announce;
use crate::overlay::parts::{Place, fixed, merged};
use crate::overlay::select::single;
use crate::overlay::{Align, Side, Slot};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use std::sync::Arc;

/// Choix proposés, fixes ou réactifs.
///
/// Accepte `["Pomme", "Poire"]`, `[("apple", "Pomme")]`, un `Vec`, ou un signal de [`Choices`].
#[derive(Clone, Copy)]
pub struct ComboboxItems(Signal<Choices>);

impl ComboboxItems {
    pub(super) fn signal(self) -> Signal<Choices> {
        self.0
    }
}

impl<C: IntoChoice, const N: usize> From<[C; N]> for ComboboxItems {
    fn from(items: [C; N]) -> Self {
        Self(Signal::stored(items.into()))
    }
}
impl<C: IntoChoice> From<Vec<C>> for ComboboxItems {
    fn from(items: Vec<C>) -> Self {
        Self(Signal::stored(items.into()))
    }
}
impl From<Choices> for ComboboxItems {
    fn from(items: Choices) -> Self {
        Self(Signal::stored(items))
    }
}
impl From<Signal<Choices>> for ComboboxItems {
    fn from(items: Signal<Choices>) -> Self {
        Self(items)
    }
}
impl From<RwSignal<Choices>> for ComboboxItems {
    fn from(items: RwSignal<Choices>) -> Self {
        Self(items.into())
    }
}
impl From<Memo<Choices>> for ComboboxItems {
    fn from(items: Memo<Choices>) -> Self {
        Self(items.into())
    }
}

/// Façon d'afficher une valeur choisie parmi d'autres.
#[derive(Clone)]
pub struct EachValue(Arc<dyn Fn(String) -> AnyView + Send + Sync>);

impl<F, V> From<F> for EachValue
where
    F: Fn(String) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    fn from(view: F) -> Self {
        Self(Arc::new(move |value| view(value).into_any()))
    }
}

/// Élément près duquel la liste s'ouvre, à la place du champ.
#[derive(Clone, Copy)]
pub struct ComboboxAnchor(Slot);

/// Crée l'ancre à poser sur [`ComboboxChips`] et à donner à [`ComboboxContent`].
pub fn use_combobox_anchor() -> ComboboxAnchor {
    ComboboxAnchor(Slot::new())
}

/// Liste de choix avec recherche.
///
/// Le champ filtre les éléments dont la valeur figure dans `items`. Placé dans [`ComboboxContent`],
/// il s'affiche avec la liste, ouverte par un [`ComboboxTrigger`].
///
/// ```ignore
/// <Combobox items=["Next.js", "Astro"]>
///     <ComboboxInput attr:placeholder="Choisir un framework" />
///     <ComboboxContent>
///         <ComboboxEmpty>"Aucun résultat."</ComboboxEmpty>
///         <ComboboxList>
///             <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
///             <ComboboxItem value="Astro">"Astro"</ComboboxItem>
///         </ComboboxList>
///     </ComboboxContent>
/// </Combobox>
/// ```
#[component]
pub fn Combobox(
    /// Tous les choix possibles, avec le libellé dans lequel chercher.
    #[prop(into)]
    items: ComboboxItems,
    /// Valeur imposée, vide pour aucun choix. Sans cette prop, la liste gère son état elle-même.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: String,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    /// Permet plusieurs choix, à lire dans `values`.
    #[prop(optional)]
    multiple: bool,
    /// Valeurs imposées d'une liste à choix multiple.
    #[prop(into, optional)]
    values: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_values: Values,
    #[prop(into, optional)] on_values_change: Option<Callback<Vec<String>>>,
    /// Prévenu de chaque changement du texte recherché.
    #[prop(into, optional)]
    on_search: Option<Callback<String>>,
    /// Met le premier résultat en surbrillance pendant la frappe.
    #[prop(optional)]
    auto_highlight: bool,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page tant que la liste est ouverte.
    #[prop(optional)]
    modal: bool,
    /// Ouvre la liste sur l'élément choisi ; une lettre tapée sur le bouton fermé en choisit un autre.
    #[prop(default = true)]
    follow_choice: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] read_only: MaybeProp<bool>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du champ, ou du bouton si le champ est dans la liste.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let on = |prop: MaybeProp<bool>| Signal::derive(move || prop.get().unwrap_or(false));
    let chosen = if multiple {
        Controlled::new(move || values.get(), default_values.0, on_values_change)
    } else {
        let notify = on_value_change
            .map(|f| Callback::new(move |chosen: Vec<String>| f.run(chosen.into_iter().next().unwrap_or_default())));
        Controlled::new(move || value.get().map(single), single(default_value), notify)
    };
    let state = State::new(ComboboxOptions {
        state: Controlled::new(move || open.get(), default_open, on_open_change),
        chosen,
        multiple,
        modal,
        inline: false,
        auto_highlight,
        choices: items.0,
        on_text: on_search,
        id,
        disabled: on(disabled),
        read_only: on(read_only),
        required: on(required),
        filtered: None,
        chooser: None,
        list_id: None,
        text: None,
        free: false,
        tracked: follow_choice,
    });
    let extra = move || {
        let name = name.get().filter(|_| multiple)?;
        let fields =
            chosen.get().into_iter().map(|value| view! { <input type="hidden" name=name.clone() value=value /> });
        Some(fields.collect_view())
    };
    let field = move || if multiple { String::new() } else { serialized(&chosen.get(), false) };
    view! {
        <Provider value=state>{children.map(|c| c())}</Provider>
        <input
            id=move || state.id.get().filter(|_| multiple || name.get().is_none()).map(|id| format!("{id}-hidden-input"))
            name=move || name.get().filter(|_| !multiple)
            prop:value=field
            value=field
            disabled=move || state.disabled.get()
            required=move || state.required.get() && !(multiple && !chosen.get().is_empty())
            readonly=move || state.read_only.get()
            style=move || if name.get().is_some() && !multiple { VISUALLY_HIDDEN_INPUT } else { VISUALLY_HIDDEN }
            tabindex="-1"
            aria-hidden="true"
            on:focus=move |_| state.take_focus()
            on:change=move |ev| state.fill(&event_target_value(&ev))
        />
        {extra}
    }
}

// ------------------------------------------------------------------ champ et boutons

/// Champ de recherche, avec ses boutons d'ouverture et d'effacement. Les attributs HTML vont au champ.
#[component]
pub fn ComboboxInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Affiche le chevron qui ouvre la liste.
    #[prop(default = true)]
    show_trigger: bool,
    /// Affiche un bouton d'effacement quand un choix est fait.
    #[prop(optional)]
    show_clear: bool,
    /// Texte imposé, à tenir à jour avec `on:input`. Sans cette prop, la liste gère le texte elle-même.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Ornements supplémentaires du champ.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let state = expect_context::<State>();
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let field = Field {
        slot: "input-group-control",
        class: Signal::stored(
            "cn-input w-full min-w-0 outline-none file:inline-flex file:border-0 file:bg-transparent file:text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 cn-input-group-input flex-1"
                .to_string(),
        ),
        id,
        disabled: off,
        keys: None,
        popup: "listbox",
        shown: value,
    };
    let element = ElementSlot::new();
    let class = merged("cn-combobox-input w-auto", class);
    forward_attrs(element, move |attrs| {
        view! {
            <InputGroup class=class>
                {input(state, field, element, attrs)}
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    {show_trigger.then(|| view! {
                        <ComboboxTrigger
                            data_slot="input-group-button"
                            disabled=off
                            class="group-has-data-[slot=combobox-clear]/input-group:hidden data-pressed:bg-transparent"
                            render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)
                        />
                    })}
                    {show_clear.then(|| view! { <ComboboxClear disabled=off /> })}
                </InputGroupAddon>
                {children.map(|c| c())}
            </InputGroup>
        }
        .into_any()
    })
}

/// Bouton qui ouvre la liste. Il affiche le choix quand le champ de recherche est dans la liste.
#[component]
pub fn ComboboxTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(default = "combobox-trigger")] data_slot: &'static str,
    /// Remplace le chevron affiché après le contenu.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let render = render
        .unwrap_or_else(As::button)
        .slot(data_slot)
        .class(merged(if icon.is_some() { "" } else { "cn-combobox-trigger" }, class));
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let inner = move || {
        let icon = icon.map_or_else(
            || {
                view! {
                    <Icon icon=lucide::CHEVRON_DOWN_ICON class="cn-combobox-trigger-icon pointer-events-none" />
                }
                .into_any()
            },
            |icon| icon.run(),
        );
        view! { {children.map(|c| c())} {icon} }.into_any()
    };
    trigger(expect_context::<State>(), render, id, disabled, Box::new(inner))
}

/// Bouton qui efface le choix et le texte, déjà inclus dans [`ComboboxInput`] avec `show_clear`.
#[component]
pub fn ComboboxClear(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    let class = merged("cn-combobox-clear", class);
    let render = move || {
        input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)
            .replace_attrs([("tabindex", Signal::stored(Some("-1".to_string())))])
            .slot("combobox-clear")
            .class(class)
    };
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let icon = || view! { <Icon icon=lucide::XICON class="cn-combobox-clear-icon pointer-events-none" /> }.into_any();
    clear(expect_context::<State>(), render, disabled, Arc::new(icon))
}

/// Choix affiché, sans élément autour. À placer dans un [`ComboboxTrigger`] ou dans [`ComboboxChips`].
#[component]
pub fn ComboboxValue(
    /// Texte affiché sans choix.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// Remplace l'affichage des libellés : `view=|chosen: Values| format!("{} choisis", chosen.len())`.
    #[prop(into, optional)]
    view: Option<ValueView>,
    /// Affiche chaque choix séparément : `each=|value| view! { <ComboboxChip>{value}</ComboboxChip> }`.
    /// Un élément reste en place tant que sa valeur est choisie.
    #[prop(into, optional)]
    each: Option<EachValue>,
) -> impl IntoView {
    let state = expect_context::<State>();
    if let Some(EachValue(each)) = each {
        let one = move |value: String| each(value);
        return view! { <For each=move || state.chosen.get() key=Clone::clone children=one /> }.into_any();
    }
    (move || {
        let chosen = state.chosen.get();
        if let Some(ValueView(view)) = &view {
            return view(Values(chosen));
        }
        if chosen.is_empty() {
            return placeholder.get().into_any();
        }
        let names = state.choices.with(|choices| chosen.iter().map(|value| choices.name(value)).collect::<Vec<_>>());
        names.join(", ").into_any()
    })
    .into_any()
}

// ------------------------------------------------------------------ liste

#[component]
pub fn ComboboxContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le champ, en pixels.
    #[prop(into, default = 6.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Élément près duquel ouvrir la liste, à la place du champ.
    #[prop(optional)]
    anchor: Option<ComboboxAnchor>,
    children: ChildrenFn,
) -> impl IntoView {
    let place = Place { side, align, side_offset, align_offset };
    let class = merged(
        "cn-combobox-content cn-combobox-content-logical cn-menu-target cn-menu-translucent group/combobox-content relative max-h-(--available-height) w-(--anchor-width) max-w-(--available-width) min-w-[calc(var(--anchor-width)+--spacing(7))] origin-(--transform-origin) data-[chips=true]:min-w-(--anchor-width)",
        class,
    );
    let chips = fixed(if anchor.is_some() { "true" } else { "false" });
    let surface = move || As::div().slot("combobox-content").class(class).attrs([("data-chips", chips)]);
    content(
        expect_context::<State>(),
        surface,
        place,
        anchor.map(|ComboboxAnchor(slot)| slot),
        Frame::default(),
        children,
    )
}

/// La recherche masque-t-elle les éléments qui ne correspondent pas ?
#[derive(Clone, Copy)]
struct Filtered(bool);

fn is_filtered() -> bool {
    use_context::<Filtered>().is_none_or(|Filtered(on)| on)
}

#[component]
pub fn ComboboxList(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Masque les éléments qui ne correspondent pas à la recherche.
    #[prop(default = true)]
    filter: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    provide_context(Filtered(filter));
    let class = merged("cn-combobox-list overflow-y-auto overscroll-contain", class);
    let render = As::div().slot("combobox-list").class(class);
    expect_context::<State>().as_list(render).view(children)
}

/// Élément de la liste. Sa valeur doit figurer dans les `items` de [`Combobox`].
#[component]
pub fn ComboboxItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let state = expect_context::<State>();
    let (filtered, wanted) = (is_filtered(), value.clone());
    let shown = Memo::new(move |_| !filtered || state.matches.with(|matches| matches.contains(&wanted)));
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let class = merged(
        "cn-combobox-item relative flex w-full cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    move || {
        shown.get().then(|| {
            let children = children.clone();
            let render = As::div().slot("combobox-item").class(class);
            let item = item(state, render, value.clone(), disabled);
            let chosen = item.chosen;
            let inner = move || {
                view! {
                    {children()}
                    {move || chosen.get().then(|| view! {
                        <span class="cn-combobox-item-indicator" aria-hidden="true" data-selected="">
                            <Icon
                                icon=lucide::CHECK_ICON
                                class="cn-combobox-item-indicator-icon pointer-events-none"
                            />
                        </span>
                    })}
                }
                .into_any()
            };
            item.view(Box::new(inner))
        })
    }
}

/// Identifiant du titre d'un groupe.
#[derive(Clone, Copy)]
struct GroupTitle(RwSignal<Option<String>>);

/// Groupe d'éléments. Avec `items`, il disparaît quand aucun de ses éléments ne correspond à la recherche.
#[component]
pub fn ComboboxGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeurs des éléments du groupe.
    #[prop(into, optional)]
    items: Values,
    children: ChildrenFn,
) -> impl IntoView {
    let state = expect_context::<State>();
    let always = !is_filtered() || items.0.is_empty();
    let shown = Memo::new(move |_| always || state.matches.with(|m| items.0.iter().any(|value| m.contains(value))));
    let class = merged("cn-combobox-group", class);
    move || {
        shown.get().then(|| {
            let (title, children) = (RwSignal::new(None), children.clone());
            view! {
                <div
                    data-slot="combobox-group"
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
pub fn ComboboxLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let id = auto_id(MaybeProp::default());
    if let Some(GroupTitle(title)) = use_context::<GroupTitle>() {
        Effect::new(move |_| title.set(id.get()));
    }
    view! {
        <div data-slot="combobox-label" id=move || id.get() class=merged("cn-combobox-label", class)>
            {children.map(|c| c())}
        </div>
    }
}

/// Éléments d'un groupe, sans élément autour.
#[component]
pub fn ComboboxCollection(children: Children) -> impl IntoView {
    children()
}

/// Message affiché quand rien ne correspond à la recherche.
#[component]
pub fn ComboboxEmpty(#[prop(into, optional)] class: MaybeProp<String>, children: ChildrenFn) -> impl IntoView {
    let state = expect_context::<State>();
    let empty = Memo::new(move |_| state.matches.with(Vec::is_empty));
    let slot = ElementSlot::new();
    announce(slot);
    view! {
        <div
            {..slot.capture()}
            data-slot="combobox-empty"
            role="status"
            aria-live="polite"
            aria-atomic="true"
            class=merged("cn-combobox-empty", class)
        >
            {move || empty.get().then(|| children())}
        </div>
    }
}

#[component]
pub fn ComboboxSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    separator("combobox-separator", merged("cn-combobox-separator", class))
}

// ------------------------------------------------------------------ étiquettes

/// Cadre d'une liste à choix multiple : une étiquette par choix, puis le champ.
///
/// ```ignore
/// let anchor = use_combobox_anchor();
/// <Combobox multiple=true items=["Next.js", "Astro"]>
///     <ComboboxChips anchor=anchor>
///         <ComboboxValue each=|value| view! { <ComboboxChip>{value}</ComboboxChip> } />
///         <ComboboxChipsInput attr:placeholder="Ajouter…" />
///     </ComboboxChips>
///     <ComboboxContent anchor=anchor>…</ComboboxContent>
/// </Combobox>
/// ```
#[component]
pub fn ComboboxChips(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Fait de ce cadre l'ancre de la liste.
    #[prop(optional)]
    anchor: Option<ComboboxAnchor>,
    children: Children,
) -> impl IntoView {
    let render = As::div().slot("combobox-chips").class(merged("cn-combobox-chips", class));
    chips(expect_context::<State>(), render, anchor.map(|ComboboxAnchor(slot)| slot), children)
}

/// Étiquette d'un choix, avec son bouton de retrait.
#[component]
pub fn ComboboxChip(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = true)] show_remove: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-combobox-chip has-disabled:pointer-events-none has-disabled:cursor-not-allowed has-disabled:opacity-50",
        class,
    );
    let (chip, render) =
        chip(expect_context::<State>(), As::div().slot("combobox-chip").class(class), ChipRemoval::default());
    let inner = move || {
        let remove = show_remove.then(|| {
            let look = button_as(ButtonVariant::Ghost, ButtonSize::IconXs)
                .slot("combobox-chip-remove")
                .with_class("cn-combobox-chip-remove");
            let icon = || {
                view! { <Icon icon=lucide::XICON class="cn-combobox-chip-indicator-icon pointer-events-none" /> }
                    .into_any()
            };
            chip.remove_button(look).view(Some(Box::new(icon)))
        });
        view! { {children.map(|c| c())} {remove} }.into_any()
    };
    render.view(Some(Box::new(inner)))
}

/// Champ placé après les étiquettes.
#[component]
pub fn ComboboxChipsInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    let state = expect_context::<State>();
    let field = Field {
        slot: "combobox-chip-input",
        class: Signal::derive(move || {
            cn!("cn-combobox-chip-input min-w-16 flex-1 outline-none", class.get().unwrap_or_default())
        }),
        id,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        keys: None,
        popup: "listbox",
        shown: MaybeProp::default(),
    };
    let element = ElementSlot::new();
    forward_attrs(element, move |attrs| input(state, field, element, attrs))
}
