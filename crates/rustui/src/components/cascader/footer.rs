//! Pied du panneau et ses actions. D'après `cascader-footer.tsx` de ReUI (MIT).

use super::item::action_class;
use super::parts::{LIST_PAD_CLASS, footer_stops, is_rtl};
use super::use_ctx;
use crate::As;
use crate::behavior::{Controlled, auto_id};
use crate::icons::Icon;
use crate::icons::lucide;
use crate::overlay::parts::{
    Place, as_button, as_surface, as_trigger, fixed, guarded_trigger, mark, positioner, toggle_on_click,
};
use crate::overlay::position::Anchor;
use crate::overlay::{
    Align, Change, Dismiss, Focus, Forwarded, Popup, Position, Press, Reason, Restore, Side, dismiss, focus_scope,
    portal,
};
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent};

// Touches que la liste traiterait : depuis le pied, elles restent au pied.
const FOOTER_SWALLOWED_KEYS: [&str; 8] = ["Enter", " ", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"];

/// Bande d'actions sous la liste. Toujours à côté de [`super::CascaderList`], jamais dedans : la touche Entrée
/// de la liste cliquerait l'action en même temps que la ligne.
#[component]
pub fn CascaderFooter(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let ctx = use_ctx();
    let on_key = move |ev: KeyboardEvent| {
        let key = ev.key();
        if !FOOTER_SWALLOWED_KEYS.contains(&key.as_str()) {
            return;
        }
        ev.stop_propagation();
        if key != "ArrowDown" && key != "ArrowUp" {
            return;
        }
        let Some(footer) = ev.current_target().and_then(|target| target.dyn_into::<Element>().ok()) else {
            return;
        };
        let stops = footer_stops(&footer);
        let active = document().active_element();
        let Some(at) =
            active.and_then(|active| stops.iter().position(|stop| stop.unchecked_ref::<Element>() == &active))
        else {
            return;
        };
        ev.prevent_default();
        let next = if key == "ArrowDown" { stops.get(at + 1) } else { at.checked_sub(1).and_then(|at| stops.get(at)) };
        if let Some(next) = next {
            let _ = next.focus();
            return;
        }
        let input = footer
            .closest("[data-slot=\"cascader-panel\"]")
            .ok()
            .flatten()
            .and_then(|panel| panel.query_selector("[data-slot=\"cascader-input\"]").ok().flatten())
            .and_then(|input| input.dyn_into::<HtmlElement>().ok());
        if let Some(input) = input {
            let _ = input.focus();
        }
    };
    let class = move || {
        crate::cn!(
            "border-border/60 flex shrink-0 flex-col gap-0.5 border-t",
            LIST_PAD_CLASS,
            "p-(--cascader-list-pad,4px)",
            class.get().unwrap_or_default()
        )
    };
    view! {
        <div data-slot="cascader-footer" role="group" aria-label=ctx.labels.actions_label on:keydown=on_key class=class>
            {children()}
        </div>
    }
}

/// Commande du pied : un bouton avec son icône.
#[component]
pub fn CascaderAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    /// Désactivée, l'action reste atteignable au clavier et annoncée.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    #[prop(into, optional)] on_select: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let on_click = move |ev: MouseEvent| {
        if disabled.get_untracked() {
            ev.prevent_default();
            return;
        }
        if let Some(on_select) = on_select {
            on_select.run(());
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if disabled.get_untracked() && (ev.key() == "Enter" || ev.key() == " ") {
            ev.prevent_default();
        }
    };
    let class = move || crate::cn!(action_class(), class.get().unwrap_or_default());
    // Dans un sous-menu, l'action est une entrée de menu, parcourue aux flèches.
    let in_menu = use_context::<InMenu>().is_some();
    view! {
        <button
            type="button"
            data-slot="cascader-action"
            aria-disabled=move || disabled.get().then_some("true")
            data-disabled=move || disabled.get().then_some("")
            role=in_menu.then_some("menuitem")
            tabindex=in_menu.then_some("-1")
            on:click=on_click
            on:keydown=on_key
            class=class
        >
            {icon.map(|icon| view! {
                <span data-slot="cascader-action-icon" class="text-muted-foreground flex shrink-0 items-center justify-center">
                    {icon.run()}
                </span>
            })}
            <span class="min-w-0 flex-1 truncate text-start">{children()}</span>
        </button>
    }
}

// ------------------------------------------------------------------ sous-menu

const FLYOUT_SURFACE_CLASS: &str = "bg-popover text-popover-foreground data-open:animate-in data-closed:animate-out data-closed:fade-out-0 data-open:fade-in-0 data-closed:zoom-out-95 data-open:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 max-h-72 overflow-hidden ring-1 duration-100 style-vega:ring-foreground/10 style-vega:rounded-md style-vega:shadow-md style-nova:ring-foreground/10 style-nova:shadow-md style-nova:rounded-lg style-maia:ring-foreground/5 style-maia:rounded-2xl style-maia:shadow-2xl style-lyra:ring-foreground/10 style-lyra:shadow-md style-lyra:rounded-none style-mira:ring-foreground/10 style-mira:shadow-md style-mira:rounded-lg style-mira:dark:bg-popover style-luma:ring-foreground/5 style-luma:dark:ring-foreground/10 style-luma:rounded-3xl style-luma:shadow-lg style-rhea:ring-foreground/5 style-rhea:rounded-2xl style-rhea:dark:ring-foreground/10 style-rhea:shadow-lg style-sera:ring-foreground/10 style-sera:shadow-md style-sera:rounded-none";

/// Présent autour du contenu d'un sous-menu : ses actions y sont des entrées de menu.
#[derive(Clone, Copy)]
struct InMenu;

/// Sous-menu du pied, tel que le voit son contenu.
#[derive(Clone, Copy)]
pub struct CascaderSubmenuHandle {
    popup: Popup,
    trigger_id: Signal<Option<String>>,
    /// L'ouverture vient du clavier : le focus va à la première entrée.
    keyboard: StoredValue<bool>,
}

impl CascaderSubmenuHandle {
    pub fn is_open(self) -> bool {
        self.popup.open.get()
    }

    pub fn set_open(self, open: bool) {
        self.popup.set(open, Change::new(Reason::Other));
    }

    /// Ferme le sous-menu : une commande exécutée ne laisse pas la liste ouverte.
    pub fn close(self) {
        self.set_open(false);
    }

    fn close_and_return(self) {
        self.close();
        if let Some(trigger) = self.popup.trigger.peek() {
            let _ = trigger.focus();
        }
    }
}

/// Sous-menu ouvert depuis le pied, à appeler dans [`CascaderSubmenuContent`].
pub fn use_cascader_submenu() -> CascaderSubmenuHandle {
    expect_context::<CascaderSubmenuHandle>()
}

/// Entrées du menu, sans celles désactivées par l'attribut natif.
fn menu_items(popup: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(found) = popup.query_selector_all("[role=\"menuitem\"]:not([disabled])") else { return Vec::new() };
    (0..found.length()).filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok()).collect()
}

/// Ligne du pied qui ouvre un menu sur le côté, par exemple une liste de sources.
#[component]
pub fn CascaderSubmenu(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let popup = Popup::new(Controlled::new(move || open.get(), default_open, on_open_change));
    popup.on_change(move |open, change| {
        popup.instant.set(match change.reason {
            Reason::Press if change.keyboard_click => Some("click"),
            Reason::Escape if !open => Some("dismiss"),
            Reason::FocusOut => Some("focus"),
            _ => None,
        });
    });
    dismiss(popup, Dismiss { mouse: Press::Intentional, ..Dismiss::default() });
    let handle =
        CascaderSubmenuHandle { popup, trigger_id: auto_id(MaybeProp::default()), keyboard: StoredValue::new(false) };
    view! { <Provider value=handle>{children()}</Provider> }
}

#[component]
pub fn CascaderSubmenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    /// Désactivée, la ligne reste atteignable au clavier et annoncée.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let ctx = use_ctx();
    let handle = use_cascader_submenu();
    let popup = handle.popup;
    let pressed = move || popup.open.get() && popup.reason.get() == Some(Reason::Press);
    let on_click = move |ev: MouseEvent| {
        if disabled.get_untracked() {
            ev.prevent_default();
            return;
        }
        toggle_on_click(popup, &ev, false);
    };
    let on_key = move |ev: KeyboardEvent| {
        let key = ev.key();
        if disabled.get_untracked() {
            if key == "Enter" || key == " " {
                ev.prevent_default();
            }
            return;
        }
        if ev.default_prevented() {
            return;
        }
        if key == "Enter" || key == " " {
            handle.keyboard.set_value(true);
            return;
        }
        let rtl = ev.current_target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|el| is_rtl(&el));
        if key != if rtl { "ArrowLeft" } else { "ArrowRight" } {
            return;
        }
        ev.prevent_default();
        handle.keyboard.set_value(true);
        handle.set_open(true);
    };
    let class = Signal::derive(move || {
        crate::cn!(
            action_class(),
            "aria-expanded:bg-accent aria-expanded:text-accent-foreground",
            class.get().unwrap_or_default()
        )
    });
    let render = as_button(As::button().slot("cascader-submenu-trigger").class(class), Signal::stored(false));
    let trigger = as_trigger(popup, render, "dialog")
        .replace_attrs([("id", handle.trigger_id), ("aria-haspopup", fixed("menu"))])
        .attr("data-base-ui-click-trigger", "")
        .attrs([
            ("data-pressed", mark(pressed)),
            ("aria-disabled", Signal::derive(move || disabled.get().then(|| "true".to_string()))),
            ("data-disabled", mark(move || disabled.get())),
        ])
        .on(ev::click, on_click)
        .on(ev::keydown, on_key);
    let label = ctx.labels.submenu_affordance;
    let body: Children = Box::new(move || {
        view! {
            {icon.map(|icon| view! {
                <span data-slot="cascader-action-icon" class="text-muted-foreground flex shrink-0 items-center justify-center">
                    {icon.run()}
                </span>
            })}
            <span class="min-w-0 flex-1 truncate text-start">{children()}</span>
            <span class="sr-only">", " {label}</span>
            <Icon
                icon=lucide::CHEVRON_RIGHT_ICON
                attr:aria-hidden="true"
                class="text-muted-foreground -me-0.5 size-4 shrink-0 rtl:-scale-x-100"
            />
        }
        .into_any()
    });
    guarded_trigger(popup, popup.mounted.into(), trigger.view(Some(body)))
}

/// Menu ouvert sur le côté de sa ligne. Flèches, Début, Fin et la première lettre parcourent ses entrées.
#[component]
pub fn CascaderSubmenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::InlineEnd.into())] side: Signal<Side>,
    #[prop(into, default = Align::End.into())] align: Signal<Align>,
    /// Écart avec la ligne, en pixels.
    #[prop(into, default = 8.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    children: ChildrenFn,
) -> impl IntoView {
    let handle = use_cascader_submenu();
    let popup = handle.popup;
    let place = Place { side, align, side_offset, align_offset };
    let typed = StoredValue::new((String::new(), 0.0_f64));
    let on_key = move |ev: KeyboardEvent| {
        // Échap va à l'écouteur du document, qui ne ferme que la surface la plus haute.
        if ev.key() == "Escape" {
            return;
        }
        ev.stop_propagation();
        if ev.default_prevented() {
            return;
        }
        let Some(menu) = ev.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
        let items = menu_items(&menu);
        if items.is_empty() {
            return;
        }
        let active = document().active_element();
        let at = active.and_then(|active| items.iter().position(|item| item.unchecked_ref::<Element>() == &active));
        let count = items.len();
        let move_to = |next: usize| {
            ev.prevent_default();
            let _ = items[next % count].focus();
        };
        let key = ev.key();
        let close_key = if is_rtl(&menu) { "ArrowRight" } else { "ArrowLeft" };
        match key.as_str() {
            "ArrowDown" => return move_to(at.map_or(0, |at| at + 1)),
            "ArrowUp" => return move_to(at.map_or(count - 1, |at| at + count - 1)),
            "Home" => return move_to(0),
            "End" => return move_to(count - 1),
            "Tab" => return handle.close_and_return(),
            _ if key == close_key => {
                ev.prevent_default();
                return handle.close_and_return();
            }
            _ => {}
        }
        if key.chars().count() != 1 || ev.meta_key() || ev.ctrl_key() || ev.alt_key() {
            return;
        }
        let now = ev.time_stamp();
        typed.update_value(|(buffer, at)| {
            if now - *at > 500.0 {
                buffer.clear();
            }
            buffer.push_str(&key);
            *at = now;
        });
        let prefix = typed.with_value(|(buffer, _)| buffer.to_lowercase());
        // Une seule lettre cherche après l'entrée courante ; plusieurs l'incluent.
        let from = at.unwrap_or(0);
        let split = if prefix.chars().count() > 1 { from } else { from + 1 };
        let hit = items[split.min(count)..]
            .iter()
            .chain(&items[..split.min(count)])
            .find(|item| item.text_content().unwrap_or_default().trim().to_lowercase().starts_with(&prefix));
        if let Some(hit) = hit {
            ev.prevent_default();
            let _ = hit.focus();
        }
    };
    let forwarded = Forwarded::new();
    forwarded.onto(popup.surface);
    forwarded.wrap(portal(popup, None, move || {
        let position = Position::new(
            popup.floating,
            popup.side,
            move || popup.trigger.get().map(Anchor::Element),
            move || place.options(),
        );
        let class = Signal::derive(move || {
            crate::cn!(
                FLYOUT_SURFACE_CLASS,
                "flex max-w-(--available-width) min-w-48 flex-col gap-0.5 outline-hidden",
                LIST_PAD_CLASS,
                "p-(--cascader-list-pad,4px)",
                class.get().unwrap_or_default()
            )
        });
        let surface = As::div().slot("cascader-submenu-content").class(class).attrs([
            ("id", popup.surface_id),
            ("role", fixed("menu")),
            ("aria-orientation", fixed("vertical")),
            ("aria-labelledby", handle.trigger_id),
            ("data-menu-target", fixed("")),
        ]);
        let children = children.clone();
        let body: Children = Box::new(move || view! { <Provider value=InMenu>{children()}</Provider> }.into_any());
        let pick = Callback::new(move |surface: HtmlElement| {
            let by_keyboard = handle.keyboard.get_value();
            handle.keyboard.set_value(false);
            by_keyboard.then(|| menu_items(&surface).into_iter().next()).flatten()
        });
        let focus = Focus {
            modal: Signal::stored(false),
            disabled: Signal::derive(move || !popup.mounted.get()),
            restore: Restore::Surface,
            previous: Some(popup.trigger),
            next: Some(popup.guards.after_trigger),
            pick: Some(pick),
            ..Focus::default()
        };
        let surface = as_surface(popup, position, surface).on(ev::keydown, on_key);
        let surface = focus_scope(popup, focus, surface.view(Some(body)));
        positioner(popup, position, "isolate z-50", surface)
    }))
}
