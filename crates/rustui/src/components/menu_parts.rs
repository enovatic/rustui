//! Parties communes aux menus : éléments, coches, groupes et séparateurs.

use crate::As;
use crate::behavior::{Controlled, ElementSlot, Presence, flag};
use crate::icons::Icon;
use crate::icons::lucide;
use crate::overlay::menu::{Item, item, sub_trigger};
use crate::overlay::parts::{describes, mark, truth};
use leptos::context::Provider;
use leptos::prelude::*;

/// Ton d'un élément de menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MenuItemVariant {
    #[default]
    Default,
    /// Action irréversible, comme une suppression.
    Destructive,
}

impl MenuItemVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Destructive];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

/// Titre du groupe en cours, qui lui donne son nom accessible.
#[derive(Clone, Copy)]
struct GroupTitle(RwSignal<Option<String>>);

#[derive(Clone, Copy)]
struct RadioContext {
    value: Controlled<Option<String>>,
    disabled: Signal<bool>,
}

/// Emplacement de la coche.
#[derive(Clone, Copy)]
pub(super) struct Mark {
    pub class: &'static str,
    pub slot: Option<&'static str>,
}

pub(super) fn inset_by(render: As, inset: MaybeProp<bool>) -> As {
    render.attrs([("data-inset", Signal::derive(move || inset.get().map(|on| on.to_string())))])
}

fn is_on(prop: MaybeProp<bool>) -> Signal<bool> {
    Signal::derive(move || prop.get().unwrap_or(false))
}

pub(super) fn group(slot: &'static str, children: Option<Children>) -> impl IntoView {
    let title = RwSignal::new(None);
    view! {
        <Provider value=GroupTitle(title)>
            <div data-slot=slot role="group" aria-labelledby=move || title.get()>
                {children.map(|c| c())}
            </div>
        </Provider>
    }
}

pub(super) fn label(
    slot: &'static str,
    class: Signal<String>,
    inset: MaybeProp<bool>,
    children: Option<Children>,
) -> impl IntoView {
    let GroupTitle(title) = use_context().unwrap_or_else(|| GroupTitle(RwSignal::new(None)));
    let render = As::div()
        .slot(slot)
        .class(class)
        .attrs([("id", describes(title)), ("role", Signal::stored(Some("presentation".to_string())))]);
    inset_by(render, inset).view(children)
}

pub(super) fn plain_item(
    render: As,
    disabled: MaybeProp<bool>,
    close: bool,
    children: Option<Children>,
) -> impl IntoView {
    item(expect_context(), render, "menuitem", is_on(disabled), close, true, |_| {}).view(children)
}

pub(super) fn sub_trigger_view(render: As, disabled: MaybeProp<bool>, children: Option<Children>) -> impl IntoView {
    let children: Children = Box::new(move || {
        view! {
            {children.map(|c| c())}
            <Icon icon=lucide::CHEVRON_RIGHT_ICON class="cn-rtl-flip ml-auto" />
        }
        .into_any()
    });
    sub_trigger(render, is_on(disabled)).view(Some(children))
}

#[expect(clippy::too_many_arguments, reason = "une fonction privée, deux appels")]
fn checkable(
    render: As,
    role: &'static str,
    checked: Signal<bool>,
    disabled: Signal<bool>,
    close: bool,
    mark_at: Mark,
    choose: impl Fn() + 'static,
    children: Option<Children>,
) -> impl IntoView {
    let render = render.attrs([
        ("aria-checked", truth(move || checked.get())),
        ("data-checked", mark(move || checked.get())),
        ("data-unchecked", mark(move || !checked.get())),
    ]);
    let Item { render, highlighted, slot } =
        item(expect_context(), render, role, disabled, close, true, move |_| choose());
    let tick = ElementSlot::new();
    let phase = Presence::new(checked, tick);
    let children: Children = Box::new(move || {
        view! {
            <span class=mark_at.class data-slot=mark_at.slot>
                {move || {
                    checked.get().then(|| {
                        view! {
                            <span
                                {..tick.capture()}
                                aria-hidden="true"
                                data-checked=""
                                data-disabled=move || flag(disabled.get())
                                data-highlighted=move || flag(highlighted.get())
                                data-starting-style=move || phase.starting()
                            >
                                <Icon icon=lucide::CHECK_ICON />
                            </span>
                        }
                    })
                }}
            </span>
            {children.map(|c| c())}
        }
        .into_any()
    });
    Item { render, highlighted, slot }.view(Some(children))
}

pub(super) fn checkbox_item(
    render: As,
    state: Controlled<bool>,
    disabled: MaybeProp<bool>,
    close: bool,
    mark: Mark,
    children: Option<Children>,
) -> impl IntoView {
    let checked = Signal::derive(move || state.get());
    let toggle = move || state.set(!state.get_untracked());
    checkable(render, "menuitemcheckbox", checked, is_on(disabled), close, mark, toggle, children)
}

pub(super) fn radio_group(
    slot: &'static str,
    value: Controlled<Option<String>>,
    disabled: MaybeProp<bool>,
    children: Option<Children>,
) -> impl IntoView {
    let title = RwSignal::new(None);
    let disabled = is_on(disabled);
    view! {
        <Provider value=GroupTitle(title)>
            <Provider value=RadioContext { value, disabled }>
                <div
                    data-slot=slot
                    role="group"
                    aria-labelledby=move || title.get()
                    aria-disabled=move || disabled.get().then_some("true")
                    data-disabled=move || flag(disabled.get())
                >
                    {children.map(|c| c())}
                </div>
            </Provider>
        </Provider>
    }
}

pub(super) fn radio_item(
    render: As,
    value: String,
    disabled: MaybeProp<bool>,
    close: bool,
    mark: Mark,
    children: Option<Children>,
) -> impl IntoView {
    let group = expect_context::<RadioContext>();
    let disabled = Signal::derive(move || group.disabled.get() || disabled.get().unwrap_or(false));
    let checked = {
        let value = value.clone();
        Signal::derive(move || group.value.get().as_ref() == Some(&value))
    };
    let choose = move || group.value.set(Some(value.clone()));
    checkable(render, "menuitemradio", checked, disabled, close, mark, choose, children)
}

pub(super) fn separator(slot: &'static str, class: Signal<String>) -> impl IntoView {
    view! {
        <div
            data-slot=slot
            role="separator"
            aria-orientation="horizontal"
            data-orientation="horizontal"
            class=move || class.get()
        ></div>
    }
}
