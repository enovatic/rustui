//! Lignes du sélecteur, groupes et séparateurs. D'après `cascader-item.tsx` de ReUI (MIT).

use super::tree::{self, Node};
use super::{CascaderExpandTrigger, CascaderMode, CascaderNode, Ctx, use_ctx};
use crate::As;
use crate::behavior::auto_id;
use crate::components::Spinner;
use crate::icons::{Icon, lucide};
use crate::overlay::combobox::item_at;
use crate::overlay::dom::Timer;
use crate::overlay::parts::{fixed, merged};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlInputElement, KeyboardEvent, KeyboardEventInit, MouseEvent, PointerEvent};
use std::sync::Arc;

const ROW_INSET_CLASS: &str = "style-vega:[--cascader-row-inset:8px] style-nova:[--cascader-row-inset:6px] style-maia:[--cascader-row-inset:12px] style-lyra:[--cascader-row-inset:8px] style-mira:[--cascader-row-inset:8px] style-luma:[--cascader-row-inset:12px] style-rhea:[--cascader-row-inset:8px] style-sera:[--cascader-row-inset:12px]";
pub(crate) const ROW_FLUSH_CLASS: &str = "ps-[var(--cascader-row-inset,8px)]! pe-[var(--cascader-row-inset,8px)]!";
const ROW_GUTTER_CLASS: &str = "ps-[var(--cascader-row-inset,8px)]! pe-[calc(var(--cascader-row-inset,8px)*2_+_16px)]!";
const INDICATOR_CLASS: &str = "pointer-events-none absolute flex items-center justify-center style-vega:size-4 style-nova:size-4 style-maia:size-4 style-lyra:size-4 style-mira:size-3.5 style-luma:size-4 style-rhea:size-4 style-sera:size-4 end-[var(--cascader-row-inset,8px)]! rtl:right-auto!";
const ROW_THEME_CLASS: &str = "data-highlighted:bg-accent data-highlighted:text-accent-foreground not-data-[variant=destructive]:data-highlighted:**:text-accent-foreground style-vega:rounded-sm style-vega:py-1.5 style-vega:[&_svg:not([class*='size-'])]:size-4 style-nova:[&_svg:not([class*='size-'])]:size-4 style-nova:rounded-md style-nova:py-1 style-maia:[&_svg:not([class*='size-'])]:size-4 style-maia:rounded-xl style-maia:py-2 style-lyra:[&_svg:not([class*='size-'])]:size-4 style-lyra:py-2 style-lyra:rounded-none style-mira:rounded-md style-mira:py-1 style-mira:min-h-7 style-mira:[&_svg:not([class*='size-'])]:size-3.5 style-luma:[&_svg:not([class*='size-'])]:size-4 style-luma:py-2 style-luma:rounded-2xl style-luma:font-medium style-rhea:py-1.5 style-rhea:[&_svg:not([class*='size-'])]:size-4 style-rhea:rounded-xl style-rhea:min-h-7 style-sera:py-2 style-sera:rounded-none style-sera:[&_svg:not([class*='size-'])]:size-3.5";
const ROW_GAP_CLASS: &str = "style-vega:gap-2 style-nova:gap-2 style-maia:gap-2.5 style-lyra:gap-2 style-mira:gap-2 style-luma:gap-2.5 style-rhea:gap-2 style-sera:gap-2.5";
const ROW_TEXT_CLASS: &str = "style-vega:text-sm style-nova:text-sm style-maia:text-sm style-lyra:text-xs style-mira:text-xs/relaxed style-luma:text-sm style-rhea:text-sm style-sera:text-sm";
const AFFORDANCE_BOX_CLASS: &str = "flex size-5 shrink-0 items-center justify-center rounded-sm";
const AFFORDANCE_HOVER_CLASS: &str = "transition-[background-color,box-shadow,color] hover:bg-background hover:text-foreground! hover:**:text-foreground! hover:shadow-xs";
const CHECKBOX_MARK_CLASS: &str = "text-primary-foreground! **:text-primary-foreground!";
const INDICATOR_MARK_CLASS: &str = "text-foreground! **:text-foreground!";
const LABEL_CLASS: &str = "text-muted-foreground text-xs style-vega:py-1.5 style-nova:py-1.5 style-maia:py-2.5 style-lyra:py-2 style-mira:py-1.5 style-luma:py-2.5 style-rhea:py-1.5 style-sera:py-2 style-sera:uppercase style-sera:tracking-wider style-sera:font-semibold";
const SEPARATOR_CLASS: &str = "h-px style-vega:bg-border style-vega:my-1 style-nova:bg-border style-nova:my-1 style-maia:my-1 style-maia:bg-border/50 style-lyra:bg-border style-mira:my-1 style-mira:bg-border/50 style-luma:bg-border style-luma:my-1.5 style-rhea:bg-border style-rhea:my-1 style-sera:bg-border/50 style-sera:my-1.5 mx-[calc(var(--cascader-list-pad,4px)*-1)]! shrink-0";

pub(crate) fn row_shell_class() -> String {
    format!(
        "{ROW_THEME_CLASS} relative flex w-full cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 {ROW_INSET_CLASS}"
    )
}

fn row_class() -> String {
    format!("{} {ROW_GAP_CLASS} {ROW_TEXT_CLASS}", row_shell_class())
}

/// Classes d'une action du pied du panneau.
pub(crate) fn action_class() -> String {
    format!(
        "{} {ROW_TEXT_CLASS} {ROW_FLUSH_CLASS} hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground cursor-pointer gap-2 transition-colors aria-disabled:pointer-events-none aria-disabled:opacity-50",
        row_shell_class()
    )
}

/// État d'une ligne, transmis à un rendu personnalisé.
#[derive(Clone)]
pub struct CascaderItemState {
    pub branch: bool,
    pub selected: bool,
    pub disabled: bool,
    pub depth: usize,
    pub count: usize,
    /// Ancêtres de l'élément, quand la ligne montre son chemin.
    pub path: Vec<CascaderNode>,
}

/// Rendu d'une partie de ligne à partir de l'élément et de son état.
/// `None` garde le rendu par défaut.
pub type CascaderItemView = Arc<dyn Fn(&CascaderNode, &CascaderItemState) -> Option<AnyView> + Send + Sync>;

/// Ligne de la liste. [`CascaderItems`] en rend une par élément ; à utiliser seul pour une ligne sur mesure.
#[component]
pub fn CascaderItem(
    /// Élément affiché.
    #[prop(into)]
    node: CascaderNode,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Profondeur, déduite de l'arbre sinon.
    #[prop(optional)]
    depth: Option<usize>,
    /// Montre le chemin de l'élément sous son libellé.
    #[prop(optional)]
    show_path: bool,
    /// Branche ouverte, en mode arbre.
    #[prop(optional)]
    expanded: Option<bool>,
    /// Retrait par niveau du mode arbre, en pixels.
    #[prop(default = 16)]
    indent: usize,
    #[prop(into, optional)] set_size: MaybeProp<usize>,
    #[prop(into, optional)] pos_in_set: MaybeProp<usize>,
    /// Rendu en bouton, hors de la liste parcourue au clavier : les colonnes déjà quittées.
    #[prop(optional)]
    as_button: bool,
    /// Branche dont la colonne suivante montre les enfants.
    #[prop(into, optional)]
    open: Signal<bool>,
    /// Rang dans le niveau, pour une ligne d'une liste fenêtrée.
    #[prop(optional)]
    index: Option<usize>,
    /// Position d'une ligne fenêtrée.
    #[prop(into, optional)]
    row_style: Option<Signal<String>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = use_ctx();
    let (render, render_label) = (ctx.render_item.get_value(), ctx.render_label.get_value());
    let node =
        ctx.index.with_untracked(|index| index.0.by_value.get(&node.value).cloned()).unwrap_or_else(|| Arc::new(node));
    if node.is_more() {
        return more_row(ctx, node, depth, indent, class, as_button, (set_size, pos_in_set), (index, row_style))
            .into_any();
    }
    let value = node.value.clone();
    let shared = StoredValue::new(node.clone());
    let with = move |f: fn(Ctx, &CascaderNode) -> bool| Signal::derive(move || shared.with_value(|node| f(ctx, node)));
    let branch = with(Ctx::is_branch);
    let selectable = with(Ctx::is_selectable);
    let disabled = with(Ctx::is_disabled);
    let selected = with(Ctx::is_selected);
    let indeterminate = Signal::derive(move || !selected.get() && shared.with_value(|node| ctx.is_indeterminate(node)));
    let depth = depth.unwrap_or_else(|| ctx.index.with_untracked(|index| index.0.depth(&value)).unwrap_or(0));
    let count = Signal::derive(move || {
        if branch.get() { shared.with_value(|node| ctx.index.with(|index| tree::count(&index.0, node))) } else { 0 }
    });
    let descendants =
        Signal::derive(move || if branch.get() { shared.with_value(|node| ctx.selected_descendants(node)) } else { 0 });
    let shows_selected_count = Signal::derive(move || ctx.multiple && descendants.get() > 0);
    let trailing = Signal::derive(move || if shows_selected_count.get() { descendants.get() } else { count.get() });
    let mode = ctx.mode;
    let tree_mode = mode == CascaderMode::Tree;
    let leading_checkbox = tree_mode && ctx.multiple;
    let shows_indicator = ctx.indicator || ctx.multiple;
    let labels = ctx.labels;

    let class = Signal::derive(move || {
        let flush = leading_checkbox || !shows_indicator || (branch.get() && !ctx.branches_selectable);
        crate::cn!(
            row_class(),
            if flush { ROW_FLUSH_CLASS } else { ROW_GUTTER_CLASS },
            if tree_mode { "ps-[calc(var(--cascader-row-inset,8px)_+_var(--cascader-indent,0px))]!" } else { "" },
            if open.get() { "bg-accent/60 text-accent-foreground" } else { "" },
            class.get().unwrap_or_default()
        )
    });
    let style = (tree_mode && depth > 0).then(|| format!("--cascader-indent:{}px", depth * indent));
    let is_expanded = expanded.unwrap_or(false);
    let text = |on: Signal<bool>, value: &'static str| Signal::derive(move || on.get().then(|| value.to_string()));
    let render_as = As::div().slot("cascader-item").class(class).attrs([
        ("data-branch", text(branch, "true")),
        ("data-selected", text(selected, "true")),
        ("data-indeterminate", text(indeterminate, "true")),
        ("data-depth", fixed(&depth.to_string())),
        ("data-expanded", Signal::stored(is_expanded.then(|| "true".to_string()))),
        ("data-index", Signal::stored(index.map(|at| at.to_string()))),
        (
            "style",
            match row_style {
                Some(row) => {
                    let indent = style.clone();
                    Signal::derive(move || {
                        Some(indent.iter().cloned().chain([row.get()]).collect::<Vec<_>>().join(";"))
                    })
                }
                None => Signal::stored(style.clone()),
            },
        ),
        ("aria-checked", text(indeterminate, "mixed")),
        ("aria-setsize", Signal::derive(move || set_size.get().map(|n| n.to_string()))),
        ("aria-posinset", Signal::derive(move || pos_in_set.get().map(|n| n.to_string()))),
    ]);
    let render_as = if tree_mode {
        render_as.attrs([
            ("role", fixed("treeitem")),
            ("aria-level", fixed(&(depth + 1).to_string())),
            ("aria-expanded", Signal::derive(move || branch.get().then(|| is_expanded.to_string()))),
        ])
    } else {
        render_as.attrs([("aria-haspopup", text(branch, "listbox"))])
    };
    let state = move || CascaderItemState {
        branch: branch.get_untracked(),
        selected: selected.get_untracked(),
        disabled: disabled.get_untracked(),
        depth,
        count: count.get_untracked(),
        path: if show_path {
            shared.with_value(|node| {
                let chain = ctx.index.with_untracked(|index| tree::path(&index.0, &node.value));
                chain.iter().take(chain.len().saturating_sub(1)).map(|n| (**n).clone()).collect()
            })
        } else {
            Vec::new()
        },
    };
    // Chargement des enfants de la ligne : l'affordance devient une roue, puis une flèche de nouvel essai.
    let children_state = {
        let value = value.clone();
        Signal::derive(move || {
            ctx.loader.state(&value).map(|state| {
                if state.error {
                    "error"
                } else if state.loading {
                    "loading"
                } else {
                    "idle"
                }
            })
        })
    };
    let affordance_state = Signal::derive(move || children_state.get().unwrap_or("idle"));
    let affordance_icon = move |class: &'static str| {
        move || match affordance_state.get() {
            "loading" => view! { <Spinner attr:aria-hidden="true" class="size-4" /> }.into_any(),
            "error" => view! { <Icon icon=lucide::ROTATE_CW_ICON class="size-4" /> }.into_any(),
            _ => view! { <Icon icon=lucide::CHEVRON_RIGHT_ICON class=class /> }.into_any(),
        }
    };
    let chevron_click = move |ev: MouseEvent| {
        ev.stop_propagation();
        if !disabled.get_untracked() {
            shared.with_value(|node| if as_button { ctx.navigate_at(node, depth) } else { ctx.navigate(node) });
        }
    };
    let expander_click = move |ev: MouseEvent| {
        ev.stop_propagation();
        shared.with_value(|node| {
            if is_expanded {
                if !disabled.get_untracked() || ctx.expanded.get_untracked().contains(&node.value) {
                    ctx.toggle_expanded(&node.value);
                }
            } else if !disabled.get_untracked() {
                ctx.navigate(node);
            }
        });
    };
    let checkbox = move || {
        let mark_icon = move || {
            if indeterminate.get() {
                view! {
                    <Icon
                        icon=lucide::MINUS_ICON
                        attr:data-slot="cascader-item-dash"
                        class=format!("{CHECKBOX_MARK_CLASS} size-3")
                    />
                }
                .into_any()
            } else {
                view! {
                    <Icon
                        icon=lucide::CHECK_ICON
                        attr:data-slot="cascader-item-tick"
                        class=format!("{CHECKBOX_MARK_CLASS} size-3 opacity-0 in-data-[selected]:opacity-100")
                    />
                }
                .into_any()
            }
        };
        view! {
            <span
                data-slot="cascader-item-checkbox"
                class="border-input in-data-[selected]:bg-primary in-data-[selected]:border-primary in-data-[selected]:text-primary-foreground in-data-[indeterminate]:bg-primary in-data-[indeterminate]:border-primary in-data-[indeterminate]:text-primary-foreground flex size-4 shrink-0 items-center justify-center rounded-[4px] border transition-colors"
            >
                {mark_icon}
            </span>
        }
    };
    let body = move || -> AnyView {
        if let Some(custom) = render.as_ref().and_then(|render| shared.with_value(|node| render(node, &state()))) {
            return custom;
        }
        if let Some(children) = &children {
            return children().into_any();
        }
        let expander = tree_mode.then(|| {
            if branch.get() {
                view! {
                    <span
                        data-slot="cascader-item-expander"
                        aria-hidden="true"
                        data-state=affordance_state
                        on:click=expander_click
                        class=move || {
                            let state = affordance_state.get();
                            format!(
                                "-ms-0.5 {} {AFFORDANCE_BOX_CLASS} {AFFORDANCE_HOVER_CLASS}{}{}",
                                if state == "error" { "text-destructive" } else { "text-muted-foreground" },
                                if disabled.get() && is_expanded { " pointer-events-auto" } else { "" },
                                if state == "loading" { " pointer-events-none" } else { "" },
                            )
                        }
                    >
                        {affordance_icon(
                            if is_expanded {
                                "size-4 transition-transform rotate-90"
                            } else {
                                "size-4 transition-transform rtl:-scale-x-100"
                            },
                        )}
                    </span>
                }
                .into_any()
            } else {
                view! {
                    <span
                        data-slot="cascader-item-expander-spacer"
                        aria-hidden="true"
                        class=format!("-ms-0.5 {AFFORDANCE_BOX_CLASS}")
                    ></span>
                }
                .into_any()
            }
        });
        let leading = leading_checkbox.then(|| {
            if selectable.get() {
                checkbox().into_any()
            } else {
                view! { <span data-slot="cascader-item-checkbox-spacer" aria-hidden="true" class="size-4 shrink-0"></span> }
                    .into_any()
            }
        });
        let icon = shared.with_value(|node| node.icon.clone()).map(|icon| {
            view! {
                <span data-slot="cascader-item-icon" class="text-muted-foreground flex shrink-0 items-center justify-center">
                    {icon.run()}
                </span>
            }
        });
        let custom_label =
            render_label.as_ref().and_then(|render_label| shared.with_value(|node| render_label(node, &state())));
        let label = match custom_label {
            Some(custom_label) => custom_label,
            None => {
                let (label, description) = shared.with_value(|node| (node.label.clone(), node.description.clone()));
                view! {
                    <span class="w-full truncate text-start">{label}</span>
                    {description.map(|description| view! {
                        <span data-slot="cascader-item-description" class="text-muted-foreground w-full truncate text-start text-xs">
                            {description}
                        </span>
                    })}
                }
                .into_any()
            }
        };
        let path = show_path.then(|| item_path(ctx, &shared.get_value()));
        let details = move || {
            let parts = [
                branch.get().then(|| (labels.item_count)(count.get())),
                shows_selected_count.get().then(|| (labels.selected_count)(descendants.get())),
                (branch.get() && !tree_mode).then(|| labels.branch_affordance.to_string()),
                (as_button && selected.get()).then(|| labels.selected_state.to_string()),
                (as_button && indeterminate.get()).then(|| labels.partially_selected_state.to_string()),
            ];
            let text: String = parts.into_iter().flatten().map(|detail| format!(", {detail}")).collect();
            (!text.is_empty()).then(|| view! { <span data-slot="cascader-item-details" class="sr-only">{text}</span> })
        };
        let count_view = move || {
            let selected_count = shows_selected_count.get();
            (trailing.get() > 0).then(|| {
                view! {
                    <span
                        data-slot="cascader-item-count"
                        data-selected-count=selected_count.then_some("")
                        class=selected_count.then_some("text-primary!")
                    >
                        {trailing.get()}
                    </span>
                }
            })
        };
        let trailing_view = move || {
            (branch.get() && !tree_mode).then(|| {
                let pressable = selectable.get();
                view! {
                    <span
                        data-slot="cascader-item-trailing"
                        aria-hidden="true"
                        class="text-muted-foreground ms-auto flex shrink-0 items-center gap-1 text-xs tabular-nums"
                    >
                        {count_view}
                        <span
                            data-slot="cascader-item-chevron"
                            data-state=affordance_state
                            class=move || {
                                let state = affordance_state.get();
                                crate::cn!(
                                    "-me-0.5",
                                    AFFORDANCE_BOX_CLASS,
                                    if pressable { AFFORDANCE_HOVER_CLASS } else { "" },
                                    if state == "error" { "text-destructive" } else { "" },
                                    if state == "loading" { "pointer-events-none" } else { "" }
                                )
                            }
                            on:click=move |ev| if pressable { chevron_click(ev) }
                            on:mousedown=move |ev: MouseEvent| if as_button { ev.prevent_default() }
                        >
                            {affordance_icon("size-4 rtl:-scale-x-100")}
                        </span>
                    </span>
                }
            })
        };
        let tree_count = move || {
            (branch.get() && tree_mode && trailing.get() > 0).then(|| {
                let selected_count = shows_selected_count.get();
                view! {
                    <span
                        data-slot="cascader-item-count"
                        data-selected-count=selected_count.then_some("")
                        aria-hidden="true"
                        class=if selected_count { "text-muted-foreground ms-auto shrink-0 text-xs tabular-nums text-primary!" } else { "text-muted-foreground ms-auto shrink-0 text-xs tabular-nums" }
                    >
                        {trailing.get()}
                    </span>
                }
            })
        };
        let indicator = move || {
            let shown = selectable.get() && !leading_checkbox && shows_indicator;
            let mounted = ctx.multiple || selected.get() || (!as_button && indeterminate.get());
            (shown && mounted).then(|| {
                let inner = if ctx.multiple {
                    checkbox().into_any()
                } else {
                    view! {
                        <Icon
                            icon=lucide::CHECK_ICON
                            attr:data-slot="cascader-item-check"
                            class=format!("pointer-events-none {INDICATOR_MARK_CLASS}")
                        />
                    }
                    .into_any()
                };
                view! {
                    <span
                        data-slot="cascader-item-indicator"
                        class=INDICATOR_CLASS
                        aria-hidden=(!as_button).then_some("true")
                        data-selected=move || (!as_button && selected.get()).then_some("")
                    >
                        {inner}
                    </span>
                }
            })
        };
        view! {
            {expander}
            {leading}
            {icon}
            <span class="flex min-w-0 flex-1 flex-col items-start gap-0.5">{label} {path}</span>
            {details}
            {trailing_view}
            {tree_count}
            {indicator}
        }
        .into_any()
    };
    if as_button {
        let click = move |ev: MouseEvent| {
            if disabled.get_untracked() {
                return;
            }
            shared.with_value(|node| {
                if branch.get_untracked() && !selectable.get_untracked() {
                    ctx.navigate_at(node, depth);
                } else if selectable.get_untracked() {
                    ctx.commit(node, Some(&ev));
                }
            });
        };
        let open_value = move || open.get().then_some("true");
        let controls =
            move || open.get().then(|| ctx.base_id.get().map(|id| format!("{id}-column-{}", depth + 1))).flatten();
        return view! {
            <button
                type="button"
                data-slot="cascader-item"
                data-branch=move || branch.get().then_some("true")
                data-selected=move || selected.get().then_some("true")
                data-indeterminate=move || indeterminate.get().then_some("true")
                data-depth=depth
                data-expanded=is_expanded.then_some("true")
                data-open=open_value
                style=style
                class=class
                tabindex="-1"
                disabled=move || disabled.get()
                aria-disabled=move || disabled.get().then_some("true")
                aria-expanded=open_value
                aria-controls=controls
                on:click=click
                on:mousedown=|ev: MouseEvent| ev.prevent_default()
            >
                {body}
            </button>
        }
        .into_any();
    }
    let render_as = render_as.attrs([("data-open", Signal::derive(move || open.get().then(|| "true".to_string())))]);
    let render_as = if ctx.expand_trigger == CascaderExpandTrigger::Hover && mode == CascaderMode::Columns {
        let rest = Timer::new();
        let open = move |_: PointerEvent| {
            if branch.get_untracked() && !disabled.get_untracked() {
                rest.start(HOVER_EXPAND_DELAY, move || shared.with_value(|node| ctx.navigate(node)));
            }
        };
        render_as.on(ev::pointerenter, open).on(ev::pointerleave, move |_| rest.clear())
    } else {
        render_as
    };
    let row = item_at(ctx.combobox, render_as, value.clone(), disabled, index);
    row.view(Box::new(body)).into_any()
}

/// Chemin d'un résultat de recherche, sous son libellé.
fn item_path(ctx: Ctx, node: &Node) -> Option<AnyView> {
    let chain = ctx.index.with_untracked(|index| tree::path(&index.0, &node.value));
    let ancestors = &chain[..chain.len().saturating_sub(1)];
    if ancestors.is_empty() {
        return None;
    }
    let separator = ctx.labels.path_separator;
    let parts = ancestors
        .iter()
        .enumerate()
        .map(|(i, ancestor)| {
            view! {
                {(i > 0).then(|| view! { <span aria-hidden="true">{separator}</span> })}
                <span class="truncate">{ancestor.label.clone()}</span>
            }
        })
        .collect_view();
    Some(
        view! {
            <span data-slot="cascader-item-path" class="text-muted-foreground flex w-full items-center gap-0.5 truncate text-start text-xs">
                {parts}
            </span>
        }
        .into_any(),
    )
}

/// Repos du pointeur sur une branche avant de l'ouvrir.
const HOVER_EXPAND_DELAY: f64 = 150.0;

/// Ligne « charger la suite » d'un niveau.
fn more_row(
    ctx: Ctx,
    node: Node,
    depth: Option<usize>,
    indent: usize,
    class: MaybeProp<String>,
    as_button: bool,
    (set_size, pos_in_set): (MaybeProp<usize>, MaybeProp<usize>),
    (index, row_style): (Option<usize>, Option<Signal<String>>),
) -> AnyView {
    let tree_mode = ctx.mode == CascaderMode::Tree;
    let depth = depth.unwrap_or(0);
    let style = (tree_mode && depth > 0).then(|| format!("--cascader-indent:{}px", depth * indent));
    let parent = StoredValue::new(node.more_parent().unwrap_or_default().to_string());
    let state = Signal::derive(move || parent.with_value(|parent| ctx.loader.state(parent)).unwrap_or_default());
    let loading = Signal::derive(move || state.get().loading);
    let error = Signal::derive(move || state.get().error);
    let phase = Signal::derive(move || {
        Some(
            if error.get() {
                "error"
            } else if loading.get() {
                "loading"
            } else {
                "idle"
            }
            .to_string(),
        )
    });
    let class = Signal::derive(move || {
        crate::cn!(
            row_shell_class(),
            ROW_FLUSH_CLASS,
            "text-muted-foreground justify-center gap-1.5 text-xs",
            if error.get() || loading.get() { "" } else { "hover:text-foreground" },
            if tree_mode { "ps-[calc(var(--cascader-row-inset,8px)_+_var(--cascader-indent,0px))]!" } else { "" },
            class.get().unwrap_or_default()
        )
    });
    let press = move |_: MouseEvent| {
        if error.get_untracked() {
            parent.with_value(|parent| ctx.retry_level(parent));
        } else if !loading.get_untracked() {
            parent.with_value(|parent| ctx.load_more(parent));
        }
    };
    let labels = ctx.labels;
    let loaded = node.count.unwrap_or(0);
    let body = move || {
        let text = if error.get() {
            labels.error
        } else if loading.get() {
            if loaded > 0 { labels.loading_more } else { labels.loading }
        } else {
            labels.load_more
        };
        view! {
            {move || loading.get().then(|| view! { <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" /> })}
            <span>{text}</span>
            // Du texte et non un bouton : rien de focalisable dans une ligne `option`.
            {move || error.get().then(|| view! { <span class="text-foreground font-medium">{labels.retry}</span> })}
        }
        .into_any()
    };
    if as_button {
        return view! {
            <button
                type="button"
                data-slot="cascader-item"
                data-more=""
                data-state=phase
                data-depth=depth
                style=style
                class=class
                tabindex="-1"
                on:click=press
            >
                {body}
            </button>
        }
        .into_any();
    }
    let render = As::div().slot("cascader-item").class(class).attrs([
        ("data-more", fixed("")),
        ("data-state", phase),
        ("data-depth", fixed(&depth.to_string())),
        ("data-index", Signal::stored(index.map(|at| at.to_string()))),
        (
            "style",
            match row_style {
                Some(row) => {
                    let indent = style.clone();
                    Signal::derive(move || {
                        Some(indent.iter().cloned().chain([row.get()]).collect::<Vec<_>>().join(";"))
                    })
                }
                None => Signal::stored(style.clone()),
            },
        ),
        ("aria-setsize", Signal::derive(move || set_size.get().map(|n| n.to_string()))),
        ("aria-posinset", Signal::derive(move || pos_in_set.get().map(|n| n.to_string()))),
    ]);
    let render = if tree_mode {
        render.attrs([("role", fixed("treeitem")), ("aria-level", fixed(&(depth + 1).to_string()))])
    } else {
        render
    };
    let row =
        item_at(ctx.combobox, render.on(leptos::ev::click, press), node.value.clone(), Signal::stored(false), index);
    row.view(Box::new(body)).into_any()
}

/// Une ligne par élément du niveau ouvert, ou par ligne visible de l'arbre.
#[component]
pub fn CascaderItems() -> impl IntoView {
    let ctx = use_ctx();
    move || {
        if ctx.mode == CascaderMode::Tree {
            let rows = ctx.tree_rows.get();
            return rows
                .0
                .iter()
                .map(|row| {
                    view! {
                        <CascaderItem
                            node=(*row.node).clone()
                            depth=row.depth
                            expanded=row.expanded
                            set_size=row.set_size
                            pos_in_set=row.pos_in_set
                        />
                    }
                })
                .collect_view()
                .into_any();
        }
        // Une ligne garde son élément tant qu'elle reste dans le niveau, comme une liste à clés de React :
        // le pointeur qui la quitte parce qu'elle s'est déplacée la quitte vraiment.
        let size = Signal::derive(move || ctx.rendered.with(|rows| rows.0.len()));
        let position = move |value: String| {
            Signal::derive(move || {
                ctx.rendered.with(|rows| rows.0.iter().position(|row| row.value == value).map(|at| at + 1))
            })
        };
        let each =
            move || -> Vec<Node> { ctx.rendered.get().0.iter().filter(|node| !node.is_more()).cloned().collect() };
        let key = move |node: &Node| (node.value.clone(), ctx.deep.with_untracked(Option::is_some));
        // La ligne « charger la suite » reste hors de la liste à clés : les pages arrivent avant elle sans la
        // déplacer. Elle termine le niveau tant qu'aucun élément n'y est épinglé.
        let more = Memo::new(move |_| {
            ctx.rendered.with(|rows| rows.0.iter().find(|node| node.is_more()).map(|node| node.value.clone()))
        });
        let more_view = move || {
            more.get().and_then(|value| {
                let node = ctx.rendered.with_untracked(|rows| rows.0.iter().find(|row| row.value == value).cloned())?;
                let at = position(value);
                Some(view! { <CascaderItem node=(*node).clone() set_size=size pos_in_set=at /> })
            })
        };
        view! {
            <For each=each key=key let:node>
                {
                    let show_path = ctx.deep.with_untracked(Option::is_some);
                    let at = position(node.value.clone());
                    view! { <CascaderItem node=(*node).clone() show_path=show_path set_size=size pos_in_set=at /> }
                }
            </For>
            {more_view}
        }
        .into_any()
    }
}

/// Titre d'un groupe : son identifiant nomme le groupe.
#[derive(Clone, Copy)]
struct GroupTitle(RwSignal<Option<String>>);

/// Groupe de lignes, nommé par son [`CascaderLabel`].
#[component]
pub fn CascaderGroup(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let title = RwSignal::new(None);
    provide_context(GroupTitle(title));
    view! {
        <div data-slot="cascader-group" role="group" aria-labelledby=move || title.get() class=merged("flex flex-col", class)>
            {children()}
        </div>
    }
}

/// Titre d'un groupe ; hors groupe, simple intertitre.
#[component]
pub fn CascaderLabel(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let class = Signal::derive(move || {
        crate::cn!(LABEL_CLASS, ROW_INSET_CLASS, ROW_FLUSH_CLASS, "block truncate", class.get().unwrap_or_default())
    });
    let id = use_context::<GroupTitle>().map(|GroupTitle(title)| {
        let id = auto_id(MaybeProp::default());
        Effect::new(move |_| title.set(id.get()));
        id
    });
    view! { <div data-slot="cascader-label" id=move || id.and_then(|id| id.get()) class=class>{children()}</div> }
}

#[component]
pub fn CascaderSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! {
        <div
            data-slot="cascader-separator"
            role="presentation"
            aria-hidden="true"
            aria-orientation="horizontal"
            data-orientation="horizontal"
            class=merged(SEPARATOR_CLASS, class)
        ></div>
    }
}

/// Flèches du mode arbre : ouvrir, refermer, passer au parent ou au premier enfant.
pub(crate) fn tree_key(
    ctx: Ctx,
    ev: &KeyboardEvent,
    field: &HtmlInputElement,
    caret_at_start: bool,
    caret_at_end: bool,
    forward_key: &str,
    back_key: &str,
) {
    let key = ev.key();
    let forward = key == forward_key;
    if !forward && key != back_key {
        return;
    }
    if if forward { !caret_at_end } else { !caret_at_start } {
        return;
    }
    let Some(highlighted) = ctx.highlighted() else { return };
    let rows = ctx.tree_rows.get_untracked();
    let Some(at) = rows.0.iter().position(|row| row.node.value == highlighted.value) else { return };
    let row = &rows.0[at];
    if forward {
        if !row.branch {
            return;
        }
        ev.prevent_default();
        if !row.expanded {
            ctx.navigate(&row.node);
            return;
        }
        if rows.0.get(at + 1).is_some_and(|child| child.depth == row.depth + 1) {
            move_highlight(ctx, field, at + 1);
        }
        return;
    }
    let held = untrack(|| ctx.is_disabled(&row.node)) && !ctx.expanded.get_untracked().contains(&row.node.value);
    if row.branch && row.expanded && !held {
        ev.prevent_default();
        ctx.toggle_expanded(&row.node.value);
        return;
    }
    let parent = ctx.index.with_untracked(|index| index.0.parent(&row.node.value).map(str::to_string));
    let Some(parent) = parent else { return };
    let Some(target) = rows.0.iter().position(|entry| entry.node.value == parent) else { return };
    ev.prevent_default();
    move_highlight(ctx, field, target);
}

/// Déplace la surbrillance par les flèches de la liste, pour garder son défilement et son annonce.
fn move_highlight(ctx: Ctx, field: &HtmlInputElement, target: usize) {
    let rows = ctx.tree_rows.get_untracked();
    let position = || {
        let highlighted = ctx.highlighted()?;
        rows.0.iter().position(|row| row.node.value == highlighted.value)
    };
    let Some(mut current) = position() else { return };
    for _ in 0..rows.0.len() {
        if current == target {
            return;
        }
        let key = if current > target { "ArrowUp" } else { "ArrowDown" };
        let init = KeyboardEventInit::new();
        init.set_key(key);
        init.set_bubbles(true);
        init.set_cancelable(true);
        if let Ok(event) = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init) {
            let _ = field.dispatch_event(event.unchecked_ref());
        }
        let Some(next) = position() else { return };
        let progressed =
            if key == "ArrowUp" { next < current && next >= target } else { next > current && next <= target };
        if !progressed {
            return;
        }
        current = next;
    }
}
