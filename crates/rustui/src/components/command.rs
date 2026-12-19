//! Palette de commandes.

use super::button::InputGroupAddon;
use super::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};
use super::field::caret_at_end;
use super::generated::{DialogHeader, InputGroup};
use crate::behavior::{Controlled, ElementSlot, Values};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::command::{Command as State, CommandOptions, Filter, ItemOptions};
use crate::overlay::parts::merged;
use crate::{As, cn};
use leptos::attr::any_attribute::IntoAnyAttribute;
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;
use std::sync::Arc;

/// Règle de recherche propre à l'appelant : valeur, texte cherché, mots-clés. Un résultat nul masque l'élément.
///
/// ```ignore
/// <Command filter=|value: &str, search: &str, _: &[String]| if value.contains(search) { 1.0 } else { 0.0 }>
/// ```
#[derive(Clone)]
pub struct CommandFilter(Filter);

impl<F> From<F> for CommandFilter
where
    F: Fn(&str, &str, &[String]) -> f64 + Send + Sync + 'static,
{
    fn from(filter: F) -> Self {
        Self(Arc::new(filter))
    }
}

/// Palette de commandes : un champ de recherche et une liste parcourue au clavier.
///
/// ```ignore
/// <Command>
///     <CommandInput attr:placeholder="Chercher une commande…" />
///     <CommandList>
///         <CommandEmpty>"Aucun résultat."</CommandEmpty>
///         <CommandGroup heading="Réglages">
///             <CommandItem on_select=|_| open_profile()>"Profil"</CommandItem>
///         </CommandGroup>
///     </CommandList>
/// </Command>
/// ```
#[component]
pub fn Command(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeur de l'élément sélectionné, si l'appelant la pilote.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: String,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    /// Nom de la palette pour les lecteurs d'écran.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Filtre et trie les éléments. À désactiver quand la recherche se fait ailleurs.
    #[prop(default = true)]
    should_filter: bool,
    #[prop(into, optional)] filter: Option<CommandFilter>,
    /// Après le dernier élément, les flèches reviennent au premier.
    #[prop(optional)]
    looping: bool,
    /// Le survol ne sélectionne plus l'élément.
    #[prop(optional)]
    disable_pointer_selection: bool,
    /// Ctrl+N, J, P et K parcourent aussi la liste.
    #[prop(default = true)]
    vim_bindings: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let value =
        Controlled::new(move || value.get().map(|value| value.trim().to_string()), default_value, on_value_change);
    let state = State::new(
        value,
        CommandOptions {
            filtered: should_filter,
            filter: filter.map(|CommandFilter(filter)| filter),
            looping,
            letter_keys: vim_bindings,
            hover_selects: !disable_pointer_selection,
        },
    );
    let class = merged("cn-command flex size-full flex-col overflow-hidden", class);
    let inner =
        move || view! { {state.label(label)} <Provider value=state>{children.map(|c| c())}</Provider> }.into_any();
    state.as_root(As::div().slot("command").class(class)).view(Some(Box::new(inner)))
}

/// Fenêtre qui contient une [`Command`].
#[component]
pub fn CommandDialog(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Titre lu par les lecteurs d'écran.
    #[prop(into, default = "Command Palette".to_string())]
    title: String,
    /// Description lue par les lecteurs d'écran.
    #[prop(into, default = "Search for a command to run...".to_string())]
    description: String,
    /// Affiche la croix de fermeture.
    #[prop(optional)]
    show_close_button: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let class = merged("cn-command-dialog top-1/3 translate-y-0 overflow-hidden p-0", class);
    view! {
        <Dialog open=open default_open=default_open on_open_change=Callback::new(move |open| {
            if let Some(on_open_change) = on_open_change {
                on_open_change.run(open);
            }
        })>
            <DialogHeader class="sr-only">
                <DialogTitle>{title}</DialogTitle>
                <DialogDescription>{description}</DialogDescription>
            </DialogHeader>
            <DialogContent class=class show_close_button=show_close_button>
                {children()}
            </DialogContent>
        </Dialog>
    }
}

/// Champ de recherche. Les attributs HTML vont au champ.
#[component]
pub fn CommandInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte recherché, si l'appelant le pilote.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
) -> impl IntoView {
    let state = expect_context::<State>();
    let controlled = Memo::new(move |_| value.get().is_some());
    Effect::new(move |_| {
        if let Some(text) = value.get() {
            state.search(text);
        }
    });
    let on_input = move |ev| {
        let text = event_target_value(&ev);
        if !controlled.get_untracked() {
            state.search(text.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(text);
        }
    };
    let class = move || {
        cn!(
            "cn-command-input outline-hidden disabled:cursor-not-allowed disabled:opacity-50",
            class.get().unwrap_or_default()
        )
    };
    let element = ElementSlot::new();
    caret_at_end(element);
    forward_attrs(element, move |attrs| {
        let own: Vec<_> = state
            .input_attrs()
            .into_iter()
            .map(|(name, value)| custom_attribute(name, move || value.get()).into_any_attr())
            .collect();
        view! {
            <div data-slot="command-input-wrapper" class="cn-command-input-wrapper">
                <InputGroup class="cn-command-input-group">
                    <input
                        {..element.capture()}
                        {..state.input_slot().capture()}
                        data-slot="command-input"
                        class=class
                        prop:value=move || value.get().unwrap_or_else(|| state.query.get())
                        value=move || value.get().unwrap_or_else(|| state.query.get())
                        on:input=on_input
                        spellcheck="false"
                        {..attrs}
                        {..own}
                    />
                    <InputGroupAddon>
                        <Icon icon=lucide::SEARCH_ICON class="cn-command-input-icon" />
                    </InputGroupAddon>
                </InputGroup>
            </div>
        }
        .into_any()
    })
}

#[component]
pub fn CommandList(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Nom de la liste pour les lecteurs d'écran, « Suggestions » par défaut.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-command-list overflow-x-hidden overflow-y-auto", class);
    expect_context::<State>().list(As::div().slot("command-list").class(class), label, children)
}

/// Message affiché quand rien ne correspond à la recherche.
#[component]
pub fn CommandEmpty(#[prop(into, optional)] class: MaybeProp<String>, children: ChildrenFn) -> impl IntoView {
    let class = merged("cn-command-empty", class);
    expect_context::<State>().empty(move || As::div().slot("command-empty").class(class), children)
}

/// Groupe d'éléments, masqué quand aucun ne correspond à la recherche.
#[component]
pub fn CommandGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Titre du groupe.
    #[prop(into, optional)]
    heading: MaybeProp<String>,
    /// Valeur du groupe, son titre par défaut.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Garde le groupe et ses éléments affichés pendant une recherche.
    #[prop(optional)]
    force_mount: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let render = As::div().slot("command-group").class(merged("cn-command-group", class));
    expect_context::<State>().group(render, heading, value, force_mount, children)
}

/// Séparateur, masqué pendant une recherche.
#[component]
pub fn CommandSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Garde le séparateur affiché pendant une recherche.
    #[prop(optional)]
    always_render: bool,
) -> impl IntoView {
    let class = merged("cn-command-separator", class);
    expect_context::<State>().separator(move || As::div().slot("command-separator").class(class), always_render)
}

/// Commande de la liste.
#[component]
pub fn CommandItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeur dans laquelle chercher, le texte de l'élément par défaut. Elle doit être unique dans la palette.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Autres mots qui trouvent l'élément.
    #[prop(into, optional)]
    keywords: Values,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Garde l'élément affiché pendant une recherche.
    #[prop(optional)]
    force_mount: bool,
    /// Exécuté au clic ou avec Entrée ; reçoit la valeur de l'élément.
    #[prop(into, optional)]
    on_select: Option<Callback<String>>,
    children: ChildrenFn,
) -> impl IntoView {
    let class = merged(
        "cn-command-item group/command-item data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let options = ItemOptions {
        value,
        keywords,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        forced: force_mount,
        on_select,
    };
    let inner: ChildrenFn = Arc::new(move || {
        view! {
            {children()}
            <Icon
                icon=lucide::CHECK_ICON
                class="cn-command-item-indicator ml-auto opacity-0 group-has-data-[slot=command-shortcut]/command-item:hidden group-data-[checked=true]/command-item:opacity-100"
            />
        }
        .into_any()
    });
    expect_context::<State>().item(options, move || As::div().slot("command-item").class(class), inner)
}
