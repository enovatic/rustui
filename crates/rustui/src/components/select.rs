//! Liste de choix ouverte par un bouton.

use super::menu_parts::separator;
use crate::As;
use crate::behavior::{Controlled, VISUALLY_HIDDEN, VISUALLY_HIDDEN_INPUT, Values, auto_id, flag};
use crate::icons::{Icon, IconData, lucide};
use crate::overlay::parts::{Place, merged};
use crate::overlay::select::{
    Select as State, SelectOptions, Views, content, focus_trigger, item, scroll_arrow, single, trigger,
};
use crate::overlay::{Align, Side};
use leptos::context::Provider;
use leptos::prelude::*;

/// Couples valeur et libellé d'une liste, pour afficher le choix avant même l'ouverture.
///
/// Une valeur vide représente l'absence de choix : `[("", "Choisir un fruit"), ("apple", "Pomme")]`.
/// Un texte seul sert à la fois de valeur et de libellé : `["Pomme", "Poire"]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices(pub Vec<(String, String)>);

/// Élément accepté dans une liste de [`Choices`] : un texte, ou un couple valeur et libellé.
pub trait IntoChoice {
    fn into_choice(self) -> (String, String);
}

impl IntoChoice for &str {
    fn into_choice(self) -> (String, String) {
        (self.to_string(), self.to_string())
    }
}
impl IntoChoice for String {
    fn into_choice(self) -> (String, String) {
        (self.clone(), self)
    }
}
impl<V: Into<String>, L: Into<String>> IntoChoice for (V, L) {
    fn into_choice(self) -> (String, String) {
        (self.0.into(), self.1.into())
    }
}

impl<C: IntoChoice> FromIterator<C> for Choices {
    fn from_iter<I: IntoIterator<Item = C>>(items: I) -> Self {
        Self(items.into_iter().map(IntoChoice::into_choice).collect())
    }
}
impl<C: IntoChoice, const N: usize> From<[C; N]> for Choices {
    fn from(items: [C; N]) -> Self {
        items.into_iter().collect()
    }
}
impl<C: IntoChoice> From<Vec<C>> for Choices {
    fn from(items: Vec<C>) -> Self {
        items.into_iter().collect()
    }
}

impl Choices {
    /// Libellé de la valeur, si elle figure dans la liste.
    pub fn label(&self, value: &str) -> Option<&str> {
        self.0.iter().find(|(other, _)| other == value).map(|(_, label)| label.as_str())
    }

    /// Libellé de la valeur, ou la valeur elle-même si elle ne figure pas dans la liste.
    pub(crate) fn name(&self, value: &str) -> String {
        self.label(value).unwrap_or(value).to_string()
    }
}

impl Values {
    /// Première valeur, ou une chaîne vide sans choix.
    pub fn first(&self) -> &str {
        self.0.first().map_or("", String::as_str)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn contains(&self, value: &str) -> bool {
        self.0.iter().any(|other| other == value)
    }
}

/// Façon d'afficher les valeurs choisies.
#[derive(Clone)]
pub struct ValueView(pub(super) std::sync::Arc<dyn Fn(Values) -> AnyView + Send + Sync>);

impl<F, V> From<F> for ValueView
where
    F: Fn(Values) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    fn from(view: F) -> Self {
        Self(std::sync::Arc::new(move |values| view(values).into_any()))
    }
}

/// Valeur du champ masqué : celle du choix, ou un tableau JSON pour un choix multiple.
pub(super) fn serialized(chosen: &[String], multiple: bool) -> String {
    match (multiple, chosen) {
        (_, []) => String::new(),
        (false, [first, ..]) => first.clone(),
        _ => {
            let quoted = chosen.iter().map(|value| format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")));
            format!("[{}]", quoted.collect::<Vec<_>>().join(","))
        }
    }
}

#[derive(Clone, Copy)]
struct Items(StoredValue<Choices>);

/// Liste de choix.
///
/// ```ignore
/// <Select items=[("", "Choisir un fruit"), ("apple", "Pomme")]>
///     <SelectTrigger><SelectValue /></SelectTrigger>
///     <SelectContent>
///         <SelectItem value="apple">"Pomme"</SelectItem>
///     </SelectContent>
/// </Select>
/// ```
#[component]
pub fn Select(
    /// Libellés affichés dans le déclencheur. Sans eux, la valeur elle-même est affichée.
    #[prop(into, optional)]
    items: Choices,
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
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page tant que la liste est ouverte.
    #[prop(default = true)]
    modal: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] read_only: MaybeProp<bool>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du déclencheur.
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
    let state = State::new(SelectOptions {
        state: Controlled::new(move || open.get(), default_open, on_open_change),
        chosen,
        multiple,
        modal,
        id,
        disabled: on(disabled),
        read_only: on(read_only),
        required: on(required),
    });
    let extra = move || {
        let name = name.get().filter(|_| multiple)?;
        let fields =
            chosen.get().into_iter().map(|value| view! { <input type="hidden" name=name.clone() value=value /> });
        Some(fields.collect_view())
    };
    view! {
        <Provider value=state>
            <Provider value=Items(StoredValue::new(items))>{children.map(|c| c())}</Provider>
        </Provider>
        <input
            id=move || state.id.get().filter(|_| multiple || name.get().is_none()).map(|id| format!("{id}-hidden-input"))
            name=move || name.get().filter(|_| !multiple)
            prop:value=move || serialized(&chosen.get(), multiple)
            value=move || serialized(&chosen.get(), multiple)
            disabled=move || state.disabled.get()
            required=move || state.required.get() && !(multiple && !chosen.get().is_empty())
            readonly=move || state.read_only.get()
            style=move || if name.get().is_some() { VISUALLY_HIDDEN_INPUT } else { VISUALLY_HIDDEN }
            tabindex="-1"
            aria-hidden="true"
            on:focus=move |_| focus_trigger(state)
            on:change=move |ev| state.fill(event_target_value(&ev))
        />
        {extra}
    }
}

/// Taille du déclencheur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SelectSize {
    #[default]
    Default,
    Sm,
}

impl SelectSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

#[component]
pub fn SelectTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<SelectSize>,
    /// Identifiant du bouton, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    const CHEVRON: IconData = IconData::new(lucide::CHEVRON_DOWN_ICON.class, "<path d=\"m6 9 6 6 6-6\"/>▼");
    let state = expect_context::<State>();
    let size = Signal::derive(move || Some(size.get().unwrap_or_default().as_str().to_string()));
    let class = merged(
        "cn-select-trigger flex w-fit items-center justify-between whitespace-nowrap outline-none disabled:cursor-not-allowed disabled:opacity-50 *:data-[slot=select-value]:line-clamp-1 *:data-[slot=select-value]:flex *:data-[slot=select-value]:items-center [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = As::button().slot("select-trigger").class(class).attrs([("data-size", size)]);
    let inner = move || {
        view! {
            {children.map(|c| c())}
            <Icon
                icon=CHEVRON
                class="cn-select-trigger-icon pointer-events-none"
                attr:data-popup-open=move || flag(state.popup.open.get())
            />
        }
        .into_any()
    };
    trigger(state, render, id, disabled, Box::new(inner))
}

/// Choix affiché dans le déclencheur.
#[component]
pub fn SelectValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte affiché sans choix, si la liste n'a pas de libellé pour une valeur vide.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// Remplace l'affichage des libellés : `view=|chosen: Values| format!("{} choisis", chosen.len())`.
    #[prop(into, optional)]
    view: Option<ValueView>,
) -> impl IntoView {
    let state = expect_context::<State>();
    let Items(items) = expect_context::<Items>();
    let label = move |value: &str| {
        items.with_value(|items| items.label(value).map_or_else(|| value.to_string(), str::to_string))
    };
    let content = move || {
        let chosen = state.chosen.get();
        if let Some(ValueView(view)) = &view {
            return view(Values(chosen));
        }
        let Some((first, others)) = chosen.split_first() else {
            let empty = items.with_value(|items| items.label("").map(str::to_string));
            return (!state.multiple).then_some(empty).flatten().or_else(|| placeholder.get()).into_any();
        };
        let others = others.iter().map(|value| (", ", label(value)).into_any()).collect::<Vec<_>>();
        (label(first), others).into_any()
    };
    view! {
        <span
            {..state.value.capture()}
            data-slot="select-value"
            data-placeholder=move || flag(state.chosen.get().is_empty())
            class=merged("cn-select-value", class)
        >
            {content}
        </span>
    }
}

#[component]
pub fn SelectContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Center.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Pose la liste sur le déclencheur, l'élément choisi par-dessus la valeur affichée. Sans la place
    /// nécessaire, ou au doigt, la liste s'ouvre à côté.
    #[prop(into, default = true.into())]
    align_item_with_trigger: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let place = Place { side, align, side_offset, align_offset };
    let class = merged(
        "cn-select-content cn-select-content-logical cn-menu-target cn-menu-translucent relative isolate z-50 max-h-(--available-height) w-(--anchor-width) origin-(--transform-origin) overflow-x-hidden overflow-y-auto data-[align-trigger=true]:animate-none",
        class,
    );
    let views = Views {
        up: ViewFn::from(|| view! { <SelectScrollUpButton /> }),
        down: ViewFn::from(|| view! { <SelectScrollDownButton /> }),
        children,
    };
    content(expect_context::<State>(), class, place, align_item_with_trigger, views)
}

/// Identifiant du titre d'un groupe.
#[derive(Clone, Copy)]
struct GroupTitle(RwSignal<Option<String>>);

#[component]
pub fn SelectGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let title = RwSignal::new(None);
    view! {
        <div data-slot="select-group" role="group" aria-labelledby=move || title.get() class=merged("cn-select-group", class)>
            <Provider value=GroupTitle(title)>{children.map(|c| c())}</Provider>
        </div>
    }
}

#[component]
pub fn SelectLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let id = auto_id(MaybeProp::default());
    if let Some(GroupTitle(title)) = use_context::<GroupTitle>() {
        Effect::new(move |_| title.set(id.get()));
    }
    view! {
        <div data-slot="select-label" id=move || id.get() class=merged("cn-select-label", class)>
            {children.map(|c| c())}
        </div>
    }
}

#[component]
pub fn SelectItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeur choisie avec cet élément ; vide pour revenir à aucun choix.
    #[prop(into, optional)]
    value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-select-item relative flex w-full cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = As::div().slot("select-item").class(class);
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let item = item(expect_context::<State>(), render, value, disabled);
    let chosen = item.chosen;
    let inner = move || {
        view! {
            <div class="cn-select-item-text shrink-0 whitespace-nowrap">{children.map(|c| c())}</div>
            {move || chosen.get().then(|| view! {
                <span class="cn-select-item-indicator" aria-hidden="true" data-selected="">
                    <Icon icon=lucide::CHECK_ICON class="cn-select-item-indicator-icon pointer-events-none" />
                </span>
            })}
        }
        .into_any()
    };
    item.view(Box::new(inner))
}

#[component]
pub fn SelectSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    separator("select-separator", merged("cn-select-separator pointer-events-none", class))
}

/// Flèche de défilement vers le haut, déjà incluse dans [`SelectContent`].
#[component]
pub fn SelectScrollUpButton(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let class = merged("cn-select-scroll-up-button top-0 w-full", class);
    let icon = || view! { <Icon icon=lucide::CHEVRON_UP_ICON /> }.into_any();
    scroll_arrow(expect_context::<State>(), true, "select-scroll-up-button", class, icon)
}

/// Flèche de défilement vers le bas, déjà incluse dans [`SelectContent`].
#[component]
pub fn SelectScrollDownButton(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let class = merged("cn-select-scroll-down-button bottom-0 w-full", class);
    let icon = || view! { <Icon icon=lucide::CHEVRON_DOWN_ICON /> }.into_any();
    scroll_arrow(expect_context::<State>(), false, "select-scroll-down-button", class, icon)
}
