//! Mode colonnes : tout le chemin ouvert, un niveau par colonne. D'après `cascader-columns.tsx` de ReUI (MIT).

use super::item::CascaderItem;
use super::parts::{LIST_HEIGHT_CLASS, LIST_PAD_CLASS, ROWS_CLASS, SCROLL_CLASS};
use super::{CascaderMode, CascaderSearchScope, Column, use_ctx};
use crate::As;
use crate::components::ScrollArea;
use crate::icons::{Icon, lucide};
use crate::overlay::parts::fixed;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

/// Colonnes du chemin ouvert. La dernière se parcourt au clavier ; les autres gardent leur branche ouverte en vue.
#[component]
pub fn CascaderColumns(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Largeur d'une colonne, par exemple `"240px"`.
    #[prop(into, default = "220px".to_string().into())]
    column_width: Signal<String>,
    /// Hauteur maximale commune, à la place de celle du sélecteur.
    #[prop(into, optional)]
    max_height: Option<Signal<String>>,
) -> impl IntoView {
    let ctx = use_ctx();
    if ctx.mode != CascaderMode::Columns {
        return None;
    }
    let height = max_height.or(ctx.max_height);
    let style = move || {
        let width = format!("--cascader-column-width:{}", column_width.get());
        match height {
            Some(height) => format!("{width};--cascader-max-height:{}", height.get()),
            None => width,
        }
    };
    let class = move || {
        crate::cn!(
            "flex max-h-full min-h-0 items-stretch overflow-x-auto overscroll-x-contain",
            LIST_PAD_CLASS,
            class.get().unwrap_or_default()
        )
    };
    // Une colonne ne change d'identité que si son parent ou son rôle change : sa position de défilement survit.
    let key =
        |column: &Column| (column.depth, column.parent.as_ref().map(|parent| parent.value.clone()), column.active);
    Some(view! {
        <div data-slot="cascader-columns" role="group" aria-label=ctx.labels.columns_label style=style class=class>
            <For each=move || ctx.columns() key=key let(column)>
                <ColumnPanel column=column />
            </For>
        </div>
    })
}

fn panel_class() -> String {
    format!(
        "flex w-(--cascader-column-width) shrink-0 flex-col overscroll-contain not-first:w-[calc(var(--cascader-column-width)_+_1px)] not-first:border-border/60 not-first:border-s {LIST_HEIGHT_CLASS}"
    )
}

#[component]
fn ColumnPanel(column: Column) -> impl IntoView {
    let ctx = use_ctx();
    let Column { depth, parent, active } = column;
    let parent_value = parent.as_ref().map(|parent| parent.value.clone());
    let items = Signal::derive({
        let parent_value = parent_value.clone();
        move || {
            if active {
                ctx.rendered.get().0.iter().map(|node| (**node).clone()).collect::<Vec<_>>()
            } else {
                ctx.column_rows(parent_value.as_deref()).iter().map(|node| (**node).clone()).collect()
            }
        }
    });
    let rows = move || {
        let items = items.get();
        if items.is_empty() {
            let key = parent_value.clone().unwrap_or_else(|| super::tree::ROOT_KEY.to_string());
            let state = ctx.loader.state(&key).unwrap_or_default();
            let labels = ctx.labels;
            let phase = if state.error {
                "error"
            } else if state.loading {
                "loading"
            } else {
                "empty"
            };
            let body = if state.error {
                let retry = move |ev: leptos::ev::MouseEvent| {
                    if let Some(button) =
                        ev.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    {
                        super::parts::focus_home(&button);
                    }
                    ctx.retry_level(&key);
                };
                view! {
                    {labels.error}
                    " "
                    <button
                        type="button"
                        data-slot="cascader-retry"
                        on:click=retry
                        class="text-foreground hover:bg-accent focus-visible:ring-ring/50 rounded-md px-1 font-medium outline-hidden transition-colors focus-visible:ring-2"
                    >
                        {labels.retry}
                    </button>
                }
                .into_any()
            } else if state.loading {
                view! {
                    <span class="flex items-center gap-1.5">
                        <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
                        {labels.loading}
                    </span>
                }
                .into_any()
            } else {
                labels.empty.into_any()
            };
            return view! {
                <p data-slot="cascader-column-empty" data-state=phase class="text-muted-foreground px-2 py-1.5 text-sm">
                    {body}
                </p>
            }
            .into_any();
        }
        let size = items.len();
        items
            .into_iter()
            .enumerate()
            .map(|(i, node)| {
                let value = node.value.clone();
                let open = Signal::derive(move || ctx.path.get().get(depth) == Some(&value));
                if active {
                    view! { <CascaderItem node=node depth=depth open=open set_size=size pos_in_set=i + 1 /> }.into_any()
                } else {
                    view! { <CascaderItem node=node depth=depth open=open as_button=true /> }.into_any()
                }
            })
            .collect_view()
            .into_any()
    };
    let label = {
        let parent = parent.as_ref().map(|parent| parent.label.clone());
        let root = ctx.labels.root_level;
        Signal::derive(move || {
            let global = active && ctx.scope == CascaderSearchScope::Global && ctx.deep.with(Option::is_some);
            Some(if global { root.to_string() } else { parent.clone().unwrap_or_else(|| root.to_string()) })
        })
    };
    let flag = active.then(|| "true".to_string());
    let shared = As::div().slot("cascader-column").class(Signal::stored(ROWS_CLASS.to_string())).attrs([
        ("data-active", Signal::stored(flag.clone())),
        ("data-depth", fixed(&depth.to_string())),
        ("aria-label", label),
    ]);
    let body = if active {
        ctx.combobox.as_list(shared)
    } else {
        let id = Signal::derive(move || ctx.base_id.get().map(|id| format!("{id}-column-{depth}")));
        shared.attrs([("id", id), ("role", fixed("group"))])
    };
    let body = body.view(Some(Box::new(move || rows.into_any())));
    view! {
        <div data-slot="cascader-column-bounds" data-active=flag data-depth=depth class=panel_class()>
            <ScrollArea class=SCROLL_CLASS>{body}</ScrollArea>
        </div>
    }
}
