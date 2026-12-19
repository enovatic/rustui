//! Contenus de cellule prêts à l'emploi : sélection, dépliage, épinglage et chargement.

use super::{DataGridContext, use_data_grid};
use crate::cn;
use crate::components::choice::Checkbox;
use crate::components::misc::Spinner;
use crate::overlay::dom::num;
use crate::table::{GridRow, RowEdge};
use leptos::prelude::*;

const ICON_BUTTON: &str = "text-muted-foreground hover:text-foreground style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-full style-sera:rounded-none style-rhea:rounded-full inline-flex";

impl DataGridContext {
    pub(super) fn loading_message(self) -> AnyView {
        match self.custom(|custom| custom.loading_message.clone()) {
            Some(message) => message.run(),
            None => (move || self.i18n.get().loading).into_any(),
        }
    }
}

/// Message de chargement posé au centre du tableau.
#[component]
pub fn DataGridTableLoader() -> impl IntoView {
    let grid = use_data_grid();
    view! {
        <div class="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2">
            <div class="text-muted-foreground bg-card style-vega:rounded-lg style-nova:rounded-lg style-maia:rounded-2xl style-lyra:rounded-none style-mira:rounded-lg style-luma:rounded-3xl style-sera:rounded-none style-rhea:rounded-2xl flex items-center gap-2 border px-4 py-2 text-sm leading-none font-medium">
                <Spinner class="size-5 opacity-60" />
                {grid.loading_message()}
            </div>
        </div>
    }
}

/// Bouton qui épingle une ligne en haut du tableau, ou la libère.
#[component]
pub fn DataGridTableRowPin(#[prop(into)] row: GridRow) -> impl IntoView {
    let grid = use_data_grid();
    let pinned = {
        let row = row.clone();
        Memo::new(move |_| row.pinned().is_some())
    };
    let label = move || if pinned.get() { grid.i18n.get().unpin_row } else { grid.i18n.get().pin_row };
    let class = move || {
        let on = if pinned.get() { "text-primary hover:text-primary/80" } else { "" };
        cn!(ICON_BUTTON, "size-7 items-center justify-center transition-colors", on)
    };
    let solid = || {
        view! {
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="currentColor"
                stroke="none"
                inner_html=r#"<path d="M16 2l4.585 4.586-2.122 2.121L17.05 7.293l-3.535 3.536 1.413 5.658-2.12 2.121-4.244-4.243L4.322 18.6l-1.414-1.41 4.242-4.244-4.243-4.243 2.122-2.121 5.656 1.414 3.536-3.536-1.414-1.414z"></path>"#
            ></svg>
        }
        .into_any()
    };
    let outline = || {
        view! {
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                inner_html=r#"<line x1="12" y1="17" x2="12" y2="22"></line><path d="M5 17h14v-1.76a2 2 0 00-1.11-1.79l-1.78-.9A2 2 0 0115 10.76V6h1a2 2 0 000-4H8a2 2 0 000 4h1v4.76a2 2 0 01-1.11 1.79l-1.78.9A2 2 0 005 15.24z"></path>"#
            ></svg>
        }
        .into_any()
    };
    view! {
        <button
            type="button"
            aria-label=label
            class=class
            on:click=move |ev| {
                ev.stop_propagation();
                row.pin((!pinned.get_untracked()).then_some(RowEdge::Top));
            }
        >
            {move || if pinned.get() { solid() } else { outline() }}
        </button>
    }
}

/// Case à cocher d'une ligne.
#[component]
pub fn DataGridTableRowSelect(#[prop(into)] row: GridRow) -> impl IntoView {
    let grid = use_data_grid();
    let (own, part) = (row.clone(), row.clone());
    let selected = Memo::new(move |_| own.is_selected());
    let mixed = Memo::new(move |_| !selected.get() && part.is_partly_selected());
    let label = move || grid.i18n.get().select_row;
    view! {
        <Checkbox
            checked=selected
            indeterminate=mixed
            on_checked_change=move |on| row.select(on)
            class="align-[inherit]"
            on:click=move |ev| ev.stop_propagation()
            attr:aria-label=label
        />
    }
}

/// Case à cocher de l'en-tête : sélectionne toutes les lignes de la page.
#[component]
pub fn DataGridTableRowSelectAll() -> impl IntoView {
    let grid = use_data_grid();
    let all = Memo::new(move |_| grid.table.is_page_selected());
    let mixed = Memo::new(move |_| !all.get() && grid.table.is_page_partly_selected());
    let disabled = Memo::new(move |_| grid.is_loading.get() || grid.record_count.get() == 0);
    let label = move || grid.i18n.get().select_all;
    view! {
        <Checkbox
            checked=all
            indeterminate=mixed
            disabled=disabled
            on_checked_change=move |on| grid.table.select_page(on)
            class="align-[inherit]"
            attr:aria-label=label
        />
    }
}

/// Bouton qui déplie une ligne, en retrait selon sa profondeur.
#[component]
pub fn DataGridTableRowExpand(
    #[prop(into)] row: GridRow,
    /// Retrait par niveau, en pixels.
    #[prop(default = 20.0)]
    indent: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Icône à la place du chevron.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let grid = use_data_grid();
    let expanded = {
        let row = row.clone();
        Memo::new(move |_| row.is_expanded())
    };
    let label = move || if expanded.get() { grid.i18n.get().collapse_row } else { grid.i18n.get().expand_row };
    let button_class = move || {
        let size = if grid.layout().dense { "size-6" } else { "size-7" };
        cn!(ICON_BUTTON, "items-center justify-center transition-colors", size)
    };
    let chevron = || {
        view! {
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
                class="transition-transform duration-200 in-aria-[expanded=false]:-rotate-90 rtl:in-aria-[expanded=false]:rotate-90"
                inner_html=r#"<path d="m6 9 6 6 6-6"></path>"#
            ></svg>
        }
        .into_any()
    };
    let padding = format!("--data-grid-tree-padding:{}px", num(row.depth() as f64 * indent));
    let toggle = if row.can_expand() {
        let icon = children.map_or_else(chevron, |children| children());
        view! {
            <button
                type="button"
                aria-expanded=move || if expanded.get() { "true" } else { "false" }
                aria-label=label
                class=button_class
                on:click=move |ev| {
                    ev.stop_propagation();
                    row.toggle_expanded();
                }
            >
                {icon}
            </button>
        }
        .into_any()
    } else {
        view! { <span aria-hidden="true" class="w-2 shrink-0"></span> }.into_any()
    };
    let base = "inline-flex shrink-0 items-center ps-(--data-grid-tree-padding) align-middle";
    view! {
        <span
            data-slot="data-grid-table-row-expand"
            style=padding
            class=move || cn!(base, class.get().unwrap_or_default())
        >
            {toggle}
        </span>
    }
}
