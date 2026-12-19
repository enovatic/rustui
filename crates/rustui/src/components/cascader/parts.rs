//! Pièces du sélecteur : bouton, valeur, surface, panneau, navigation, liste et annonces.
//! D'après `cascader.tsx` et `cascader-nav.tsx` de ReUI (MIT).

use super::tree::{Node, Segment};
use super::{CascaderAnchor, CascaderCollapse, CascaderMode, CascaderNode, CascaderSearchScope, use_ctx};
use crate::behavior::ElementSlot;
use crate::components::ScrollArea;
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::combobox::{Combobox as State, Field, Frame, content, input, trigger};
use crate::overlay::dom::announce;
use crate::overlay::parts::{Place, fixed, mark, merged};
use crate::overlay::{Align, Side};
use crate::{As, cn};
use leptos::attr::any_attribute::IntoAnyAttribute;
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};
use std::sync::Arc;

const TRIGGER_ICON_CLASS: &str = "text-muted-foreground style-vega:size-4 style-nova:size-4 style-maia:size-4 style-lyra:size-4 style-mira:size-3.5 style-luma:size-4 style-rhea:size-4 style-sera:size-3.5";
const TRIGGER_ICON_FALLBACK_CLASS: &str = "style-vega:[&_svg:not([class*='size-'])]:size-4 style-nova:[&_svg:not([class*='size-'])]:size-4 style-maia:[&_svg:not([class*='size-'])]:size-4 style-lyra:[&_svg:not([class*='size-'])]:size-4 style-mira:[&_svg:not([class*='size-'])]:size-3.5 style-luma:[&_svg:not([class*='size-'])]:size-4 style-rhea:[&_svg:not([class*='size-'])]:size-4 style-sera:[&_svg:not([class*='size-'])]:size-3.5";
const CONTENT_SURFACE_CLASS: &str = "bg-popover text-popover-foreground data-open:animate-in data-closed:animate-out data-closed:fade-out-0 data-open:fade-in-0 data-closed:zoom-out-95 data-open:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 overflow-hidden ring-1 duration-100 style-vega:ring-foreground/10 style-vega:rounded-md style-vega:shadow-md style-nova:ring-foreground/10 style-nova:shadow-md style-nova:rounded-lg style-maia:ring-foreground/5 style-maia:rounded-2xl style-maia:shadow-2xl style-lyra:ring-foreground/10 style-lyra:shadow-md style-lyra:rounded-none style-mira:ring-foreground/10 style-mira:shadow-md style-mira:rounded-lg style-mira:dark:bg-popover style-luma:ring-foreground/5 style-luma:dark:ring-foreground/10 style-luma:rounded-3xl style-luma:shadow-lg style-rhea:ring-foreground/5 style-rhea:rounded-2xl style-rhea:dark:ring-foreground/10 style-rhea:shadow-lg style-sera:ring-foreground/10 style-sera:shadow-md style-sera:rounded-none data-[side=inline-start]:slide-in-from-right-2 data-[side=inline-end]:slide-in-from-left-2";
const EMPTY_CLASS: &str = "text-muted-foreground hidden w-full justify-center py-2 text-center group-data-empty/combobox-content:flex style-vega:text-sm style-nova:text-sm style-maia:text-sm style-lyra:text-xs style-mira:text-xs/relaxed style-luma:text-sm style-rhea:text-sm style-sera:text-sm";
pub(crate) const LIST_HEIGHT_CLASS: &str =
    "max-h-[min(var(--available-height,100vh),var(--cascader-max-height,24rem))]";
pub(crate) const LIST_PAD_CLASS: &str = "style-vega:[--cascader-list-pad:4px] style-nova:[--cascader-list-pad:4px] style-maia:[--cascader-list-pad:4px] style-lyra:[--cascader-list-pad:0px] style-mira:[--cascader-list-pad:4px] style-luma:[--cascader-list-pad:6px] style-rhea:[--cascader-list-pad:4px] style-sera:[--cascader-list-pad:6px]";
pub(crate) const SCROLL_CLASS: &str = "size-full min-h-0 **:data-[slot=scroll-area-viewport]:h-full **:data-[slot=scroll-area-viewport]:overscroll-contain **:data-[slot=scroll-area-viewport]:scroll-py-[max(var(--cascader-list-pad,4px),4px)]";
pub(crate) const ROWS_CLASS: &str = "p-(--cascader-list-pad,4px) data-empty:p-0";

fn path_chevron() -> AnyView {
    view! { <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-3 shrink-0 opacity-50 rtl:-scale-x-100" /> }.into_any()
}

fn joined(nodes: &[Node], separator: &str) -> String {
    nodes.iter().map(|node| node.label.as_str()).collect::<Vec<_>>().join(&format!(" {separator} "))
}

// ------------------------------------------------------------------ bouton

/// Bouton qui ouvre la liste et affiche le choix. Il lui faut un nom : `attr:aria-label`.
#[component]
pub fn CascaderTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Affiche le chevron après le contenu.
    #[prop(into, default = Signal::stored(true))]
    show_icon: Signal<bool>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = use_ctx();
    let invalid = ctx.invalid;
    let render = render
        .unwrap_or_else(As::button)
        .slot("cascader-trigger")
        .attrs([
            ("aria-invalid", Signal::derive(move || invalid.get().then(|| "true".to_string()))),
            ("data-invalid", mark(move || invalid.get())),
        ])
        .class(merged(TRIGGER_ICON_FALLBACK_CLASS, class));
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let inner = move || {
        let icon = move || {
            show_icon.get().then(|| {
                view! {
                    <Icon
                        icon=lucide::CHEVRON_DOWN_ICON
                        class=format!("{TRIGGER_ICON_CLASS} pointer-events-none shrink-0")
                    />
                }
            })
        };
        view! { {children.map(|c| c())} {icon} }.into_any()
    };
    trigger(ctx.combobox, render, id, disabled, Box::new(inner))
}

/// Façon d'afficher le choix dans le bouton.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CascaderValueDisplay {
    /// Le chemin, raccourci au besoin.
    #[default]
    Path,
    /// L'élément seul.
    Leaf,
    /// Le nombre d'éléments choisis.
    Count,
}

/// Affichage libre du choix : reçoit les éléments choisis et le chemin du choix unique.
pub type CascaderValueView = Arc<dyn Fn(Vec<CascaderNode>, Vec<CascaderNode>) -> AnyView + Send + Sync>;

/// Choix affiché dans le bouton : son chemin, l'élément seul, ou un nombre.
#[component]
pub fn CascaderValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] display: CascaderValueDisplay,
    /// Segments du chemin au-delà desquels il est raccourci.
    #[prop(default = 3)]
    max_segments: usize,
    #[prop(optional)] collapse: CascaderCollapse,
    /// Remplace le chevron entre deux segments.
    #[prop(into, optional)]
    separator: Option<ViewFn>,
    /// Affiche l'icône de l'élément choisi.
    #[prop(default = true)]
    show_icon: bool,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] view: Option<CascaderValueView>,
) -> impl IntoView {
    let ctx = use_ctx();
    let content = move || {
        let selected_values = ctx.selected();
        let selected: Vec<Node> = selected_values.iter().map(|value| ctx.resolve(value)).collect();
        let index = ctx.idx();
        let resolved = if selected_values.len() == 1 { super::tree::path(&index, &selected_values[0]) } else { vec![] };
        let path = if !resolved.is_empty() {
            resolved
        } else if selected.len() == 1 {
            selected.clone()
        } else {
            vec![]
        };
        if let Some(view) = &view {
            let plain = |nodes: &[Node]| nodes.iter().map(|node| (**node).clone()).collect();
            return view(plain(&selected), plain(&path));
        }
        if selected_values.is_empty() {
            return view! { <span class="text-muted-foreground truncate">{placeholder.get()}</span> }.into_any();
        }
        if display == CascaderValueDisplay::Count || (ctx.multiple && selected_values.len() > 1) {
            return (ctx.labels.selected_count)(selected_values.len()).into_any();
        }
        let Some(leaf) = path.last().cloned().or_else(|| selected.first().cloned()) else {
            return ().into_any();
        };
        let segments = if display == CascaderValueDisplay::Leaf {
            vec![Segment::Node(leaf.clone())]
        } else {
            ctx.segments(&path, max_segments, collapse)
        };
        let icon = leaf.icon.clone().filter(|_| show_icon).map(|icon| {
            view! {
                <span data-slot="cascader-value-icon" class="text-muted-foreground flex shrink-0 items-center">
                    {icon.run()}
                </span>
            }
        });
        let last = segments.len().saturating_sub(1);
        let separator = separator.clone();
        let parts = segments
            .into_iter()
            .enumerate()
            .map(|(i, segment)| {
                let gap = (i > 0).then(|| separator.as_ref().map_or_else(path_chevron, ViewFn::run));
                let body = match segment {
                    Segment::Ellipsis(hidden) => view! {
                        <span
                            data-slot="cascader-value-ellipsis"
                            title=joined(&hidden, ctx.labels.path_separator)
                            class="text-muted-foreground shrink-0"
                        >
                            "…"
                        </span>
                    }
                    .into_any(),
                    Segment::Node(node) => {
                        let class = if i < last { "truncate text-muted-foreground" } else { "truncate" };
                        view! { <span class=class>{node.label.clone()}</span> }.into_any()
                    }
                };
                view! { {gap} {body} }
            })
            .collect_view();
        view! { {icon} {parts} }.into_any()
    };
    view! {
        <span data-slot="cascader-value" class=merged("flex min-w-0 items-center gap-1 truncate", class)>
            {content}
        </span>
    }
}

// ------------------------------------------------------------------ surface

#[component]
pub fn CascaderContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le bouton, en pixels.
    #[prop(into, default = 6.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Élément près duquel s'ouvrir, à la place du bouton. Nécessaire avec [`super::CascaderChips`].
    #[prop(optional)]
    anchor: Option<CascaderAnchor>,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = use_ctx();
    let place = Place { side, align, side_offset, align_offset };
    let class = Signal::derive(move || {
        cn!(
            CONTENT_SURFACE_CLASS,
            "group/combobox-content relative flex max-h-(--available-height) max-w-(--available-width) min-w-(--anchor-width) origin-(--transform-origin) flex-col",
            class.get().unwrap_or_default()
        )
    });
    let label = ctx.labels.panel_label;
    let surface = move || {
        As::div()
            .slot("cascader-content")
            .class(class)
            .attrs([("data-menu-target", fixed("")), ("aria-label", fixed(label))])
    };
    content(ctx.combobox, surface, place, anchor.map(|CascaderAnchor(slot)| slot), Frame::default(), children)
}

/// Éléments qui arrêtent la touche Tab dans le panneau.
const TAB_STOPS: &str = "a[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex=\"-1\"])";

fn tab_stops(scope: &Element) -> Vec<HtmlElement> {
    let Ok(found) = scope.query_selector_all(TAB_STOPS) else { return Vec::new() };
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(|stop| {
            stop.get_attribute("tabindex").as_deref() != Some("-1")
                && !stop.matches("[data-slot=\"scroll-area-viewport\"]").unwrap_or(false)
                && stop.closest("[hidden],[inert],[aria-hidden='true']").ok().flatten().is_none()
        })
        .collect()
}

/// Arrêts du pied du panneau ; une action désactivée par `aria-disabled` en reste un.
pub(crate) fn footer_stops(scope: &Element) -> Vec<HtmlElement> {
    let footer = if scope.matches("[data-slot=\"cascader-footer\"]").unwrap_or(false) {
        Some(scope.clone())
    } else {
        scope.query_selector("[data-slot=\"cascader-footer\"]").ok().flatten()
    };
    footer.map_or_else(Vec::new, |footer| tab_stops(&footer))
}

/// Où va la touche Tab ; rien pour laisser le navigateur sortir du panneau.
fn tab_target(panel: &Element, from: &Element, backwards: bool) -> Option<HtmlElement> {
    let stops = tab_stops(panel);
    if let Some(at) = stops.iter().position(|stop| stop.unchecked_ref::<Element>() == from) {
        return if backwards {
            at.checked_sub(1).and_then(|at| stops.get(at).cloned())
        } else {
            stops.get(at + 1).cloned()
        };
    }
    let (preceding, following) = (2, 4);
    if backwards {
        stops.into_iter().rev().find(|stop| from.compare_document_position(stop) & preceding != 0)
    } else {
        stops.into_iter().find(|stop| from.compare_document_position(stop) & following != 0)
    }
}

/// Contenu de la surface ; guide la touche Tab entre ses parties.
#[component]
pub fn CascaderPanel(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let ctx = use_ctx();
    let on_key = move |ev: KeyboardEvent| {
        if ev.key() != "Tab" || ev.default_prevented() || ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
            return;
        }
        let panel = ev.current_target().and_then(|t| t.dyn_into::<Element>().ok());
        let target = ev.target().and_then(|t| t.dyn_into::<Element>().ok());
        let (Some(panel), Some(target)) = (panel, target) else { return };
        if !panel.contains(Some(&target)) {
            return;
        }
        if let Some(next) = tab_target(&panel, &target, ev.shift_key()) {
            ev.prevent_default();
            let _ = next.focus();
        }
    };
    view! {
        <div
            data-slot="cascader-panel"
            data-mode=ctx.mode.as_str()
            class=merged("flex max-h-full min-h-0 w-full flex-col", class)
            on:keydown=on_key
        >
            {children()}
        </div>
    }
}

// ------------------------------------------------------------------ navigation

#[component]
pub fn CascaderNav(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="cascader-nav"
            class=merged("border-border/60 flex shrink-0 flex-col gap-1 border-b px-1.5 py-1", class)
        >
            {children()}
        </div>
    }
}

/// Bouton qui remonte d'un niveau, présent hors du premier niveau.
#[component]
pub fn CascaderBack(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let ctx = use_ctx();
    let shown = move || ctx.mode == CascaderMode::Drill && !ctx.path.get().is_empty();
    let class = Signal::derive(move || {
        cn!(
            "text-muted-foreground hover:bg-accent hover:text-accent-foreground focus-visible:ring-ring/50 flex shrink-0 items-center justify-center rounded-md outline-hidden transition-colors focus-visible:ring-2",
            "style-vega:size-6 style-nova:size-6 style-maia:size-7 style-lyra:size-6 style-mira:size-5 style-luma:size-6 style-rhea:size-6 style-sera:size-6",
            class.get().unwrap_or_default()
        )
    });
    move || {
        shown().then(|| {
            view! {
                <button
                    data-slot="cascader-back"
                    type="button"
                    aria-label=ctx.labels.back
                    class=class
                    on:click=move |_| ctx.pop_level()
                >
                    <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4 rtl:-scale-x-100" />
                </button>
            }
        })
    }
}

/// Chemin du niveau ouvert ; chaque segment ramène à son niveau.
#[component]
pub fn CascaderBreadcrumb(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = 3)] max_segments: usize,
    #[prop(optional)] collapse: CascaderCollapse,
    /// Les segments ramènent à leur niveau.
    #[prop(default = true)]
    interactive: bool,
) -> impl IntoView {
    let ctx = use_ctx();
    let class = Signal::derive(move || {
        cn!(
            "text-muted-foreground flex min-w-0 shrink-0 items-center gap-0.5 pt-1.5 pb-0.5 text-xs",
            "style-vega:px-3 style-nova:px-2.5 style-maia:px-4 style-lyra:px-2 style-mira:px-3 style-luma:px-4.5 style-rhea:px-3 style-sera:px-4.5",
            class.get().unwrap_or_default()
        )
    });
    move || {
        let path = ctx.path.get();
        let index = ctx.idx();
        let nodes: Vec<Node> = path.iter().filter_map(|value| index.by_value.get(value).cloned()).collect();
        if ctx.mode != CascaderMode::Drill || nodes.is_empty() {
            return None;
        }
        let current = nodes.last().map(|node| node.value.clone());
        let segments = ctx.segments(&nodes, max_segments, collapse);
        let parts = segments
            .into_iter()
            .enumerate()
            .map(|(i, segment)| {
                let gap = (i > 0).then(path_chevron);
                let body = match segment {
                    Segment::Ellipsis(hidden) => view! {
                        <span
                            data-slot="cascader-breadcrumb-ellipsis"
                            title=joined(&hidden, ctx.labels.path_separator)
                            class="shrink-0"
                        >
                            "…"
                        </span>
                    }
                    .into_any(),
                    Segment::Node(node) if interactive && Some(&node.value) != current.as_ref() => {
                        let depth = path.iter().position(|value| *value == node.value);
                        view! {
                            <button
                                type="button"
                                data-slot="cascader-breadcrumb-item"
                                class="hover:text-foreground focus-visible:ring-ring/50 max-w-32 truncate rounded-sm outline-hidden transition-colors focus-visible:ring-2"
                                on:click=move |_| {
                                    if let Some(depth) = depth {
                                        ctx.go_to_depth(depth + 1);
                                    }
                                }
                            >
                                {node.label.clone()}
                            </button>
                        }
                        .into_any()
                    }
                    Segment::Node(node) => {
                        let here = Some(&node.value) == current.as_ref();
                        view! {
                            <span
                                data-slot="cascader-breadcrumb-item"
                                aria-current=here.then_some("page")
                                class=if here { "max-w-32 truncate text-foreground font-medium" } else { "max-w-32 truncate" }
                            >
                                {node.label.clone()}
                            </span>
                        }
                        .into_any()
                    }
                };
                view! { {gap} {body} }
            })
            .collect_view();
        Some(view! {
            <nav data-slot="cascader-breadcrumb" aria-label=ctx.labels.breadcrumb_label class=class>
                {parts}
            </nav>
        })
    }
}

/// Le texte s'écrit-il de droite à gauche à cet endroit ?
pub(crate) fn is_rtl(el: &Element) -> bool {
    if let Some(dir) = el.closest("[dir]").ok().flatten().and_then(|el| el.get_attribute("dir")) {
        return dir.eq_ignore_ascii_case("rtl");
    }
    window().get_computed_style(el).ok().flatten().and_then(|style| style.get_property_value("direction").ok())
        == Some("rtl".to_string())
}

/// Champ de recherche, précédé du bouton de retour.
#[component]
pub fn CascaderInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Affiche le bouton de retour.
    #[prop(default = true)]
    show_back: bool,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// Nom du champ pour un lecteur d'écran.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let ctx = use_ctx();
    let combobox: State = ctx.combobox;
    let hint_id = Signal::derive(move || ctx.base_id.get().map(|id| format!("{id}-hint")));
    let back_visible = move || show_back && ctx.mode == CascaderMode::Drill && !ctx.path.get().is_empty();
    let shown_placeholder = Signal::derive(move || {
        placeholder.get().unwrap_or_else(|| {
            let parent = if ctx.scope == CascaderSearchScope::Global { None } else { ctx.current_parent() };
            (ctx.labels.search)(parent.as_ref().map(|parent| parent.label.as_str()))
        })
    });
    let rtl = RwSignal::new(false);
    let hint = NodeRef::<leptos::html::Span>::new();
    Effect::new(move |_| {
        if let Some(hint) = hint.get() {
            rtl.set(is_rtl(&hint));
        }
    });
    let keys = Callback::new(move |ev: KeyboardEvent| ctx_keys(ctx, &ev));
    let field = Field {
        slot: "cascader-input",
        class: Signal::derive(move || {
            cn!(
                "placeholder:text-muted-foreground h-full w-full min-w-0 flex-1 bg-transparent px-1.5 text-sm outline-hidden disabled:cursor-not-allowed disabled:opacity-50",
                if back_visible() { "ps-0" } else { "" },
                class.get().unwrap_or_default()
            )
        }),
        id: MaybeProp::default(),
        disabled: Signal::stored(false),
        keys: Some(keys),
        popup: if ctx.mode == CascaderMode::Tree { "tree" } else { "listbox" },
        shown: MaybeProp::default(),
    };
    let element = ElementSlot::new();
    let invalid = ctx.invalid;
    let input = forward_attrs(element, move |mut attrs| {
        attrs.push(custom_attribute("placeholder", move || shown_placeholder.get()).into_any_attr());
        attrs.push(custom_attribute("form", move || ctx.form.get()).into_any_attr());
        attrs.push(custom_attribute("aria-label", move || aria_label.get()).into_any_attr());
        attrs.push(custom_attribute("aria-describedby", move || hint_id.get()).into_any_attr());
        attrs.push(custom_attribute("aria-invalid", move || invalid.get().then_some("true")).into_any_attr());
        attrs.push(custom_attribute("data-invalid", move || invalid.get().then_some("")).into_any_attr());
        input(combobox, field, element, attrs)
    });
    view! {
        <div
            data-slot="cascader-input-row"
            class="flex shrink-0 items-center gap-1 style-vega:h-8 style-nova:h-8 style-maia:h-9 style-lyra:h-8 style-mira:h-7 style-luma:h-8 style-rhea:h-8 style-sera:h-8"
        >
            {show_back.then(|| view! { <CascaderBack /> })}
            {input}
            <span node_ref=hint id=move || hint_id.get() class="sr-only">
                {move || (ctx.labels.keyboard_hint)(ctx.mode, rtl.get())}
            </span>
        </div>
    }
}

/// Touches du champ propres au sélecteur, traitées avant celles de la liste.
fn ctx_keys(ctx: super::Ctx, ev: &KeyboardEvent) {
    let Some(field) = ev.current_target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return };
    let query = ctx.combobox.text.get_untracked();
    let length = u32::try_from(query.encode_utf16().count()).unwrap_or(u32::MAX);
    let (start, end) = (field.selection_start().ok().flatten(), field.selection_end().ok().flatten());
    let caret_at_start = start == Some(0) && end == Some(0);
    let caret_at_end = start == Some(length) && end == Some(length);
    let key = ev.key();
    if key == "ArrowDown" && !ev.alt_key() {
        let rows = untrack(|| ctx.rendered_nodes());
        let highlighted = ctx.highlighted();
        let at_end =
            rows.is_empty() || highlighted.is_some_and(|h| rows.last().is_some_and(|last| last.value == h.value));
        if at_end {
            let panel = field.closest("[data-slot=\"cascader-panel\"]").ok().flatten();
            if let Some(stop) = panel.and_then(|panel| footer_stops(&panel).into_iter().next()) {
                ev.prevent_default();
                let _ = stop.focus();
                return;
            }
        }
    }
    let rtl = is_rtl(&field);
    let (forward, back) = if rtl { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
    if ctx.mode == CascaderMode::Tree {
        return super::item::tree_key(ctx, ev, &field, caret_at_start, caret_at_end, forward, back);
    }
    if key == forward
        && caret_at_end
        && let Some(highlighted) = ctx.highlighted()
        && untrack(|| ctx.is_branch(&highlighted))
    {
        ev.prevent_default();
        ctx.navigate(&highlighted);
        return;
    }
    if ((key == back && caret_at_start) || (key == "Backspace" && query.is_empty()))
        && !ctx.path.get_untracked().is_empty()
    {
        ev.prevent_default();
        ctx.pop_level();
    }
}

// ------------------------------------------------------------------ liste

/// Liste du niveau ouvert, dans une zone défilante.
#[component]
pub fn CascaderList(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Hauteur maximale, à la place de celle du sélecteur.
    #[prop(into, optional)]
    max_height: Option<Signal<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = use_ctx();
    let max_height = max_height.or(ctx.max_height);
    let height = move || max_height.map(|height| height.get()).filter(|height| !height.is_empty());
    let style = move || height().map(|height| format!("--cascader-max-height:{height}"));
    let tree = ctx.mode == CascaderMode::Tree;
    let render = As::div()
        .slot("cascader-list")
        .attrs([
            ("aria-label", Signal::derive(move || Some(ctx.list_name()))),
            ("data-virtualized", Signal::derive(move || ctx.virtualized.get().then(|| "true".to_string()))),
        ])
        // Les lignes fenêtrées se placent par rapport à la liste, qui porte le retrait mesuré.
        .class(Signal::derive(move || {
            cn!(ROWS_CLASS, if ctx.virtualized.get() { "relative" } else { "" }, class.get().unwrap_or_default())
        }));
    let render = ctx.combobox.as_list(render);
    let render = if tree { render.replace_attrs([("role", fixed("tree"))]) } else { render };
    let list = render.view(children);
    view! {
        <div
            data-slot="cascader-list-shell"
            style=style
            class=format!("relative flex max-h-full min-h-0 {LIST_PAD_CLASS}")
        >
            <div
                data-slot="cascader-list-bounds"
                class=format!("flex w-full min-w-0 flex-col overscroll-contain {LIST_HEIGHT_CLASS}")
            >
                <ScrollArea class=SCROLL_CLASS>{list}</ScrollArea>
            </div>
        </div>
    }
}

/// Ramène le focus dans le sélecteur après un bouton qui va disparaître : le champ de recherche,
/// sinon la surface, sinon le panneau en ligne, rendu focalisable pour l'occasion.
pub(crate) fn focus_home(from: &Element) {
    let panel = from.closest("[data-slot=\"cascader-panel\"]").ok().flatten();
    let home = panel
        .as_ref()
        .and_then(|panel| panel.query_selector("[data-slot=\"cascader-input\"]").ok().flatten())
        .or_else(|| from.closest("[data-slot=\"cascader-content\"]").ok().flatten())
        .or_else(|| panel.clone());
    let Some(home) = home.and_then(|home| home.dyn_into::<HtmlElement>().ok()) else { return };
    if panel.as_ref() == Some(home.as_ref()) && !home.has_attribute("tabindex") {
        let _ = home.set_attribute("tabindex", "-1");
    }
    let _ = home.focus();
}

/// Message affiché quand le niveau ne montre rien : vide, en chargement, ou en échec avec un nouvel essai.
#[component]
pub fn CascaderEmpty(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = use_ctx();
    let empty = Memo::new(move |_| ctx.combobox.matches.with(Vec::is_empty));
    let slot = ElementSlot::new();
    announce(slot);
    let labels = ctx.labels;
    let state = Memo::new(move |_| ctx.shown_state());
    let phase = move || {
        let state = state.get();
        if state.as_ref().is_some_and(|state| state.error) {
            "error"
        } else if state.as_ref().is_some_and(|state| state.loading) {
            "loading"
        } else {
            "empty"
        }
    };
    let retry = move |ev: leptos::ev::MouseEvent| {
        if let Some(button) = ev.current_target().and_then(|target| target.dyn_into::<Element>().ok()) {
            focus_home(&button);
        }
        ctx.retry_shown();
    };
    let body = move || {
        match phase() {
        "error" => view! {
            <span data-slot="cascader-error" class="flex flex-col items-center gap-1.5">
                <span>{labels.error}</span>
                // Un bouton ici, mais jamais dans une ligne `option`.
                <button
                    type="button"
                    data-slot="cascader-retry"
                    on:click=retry
                    class="text-foreground hover:bg-accent focus-visible:ring-ring/50 rounded-md px-2 py-0.5 font-medium outline-hidden transition-colors focus-visible:ring-2"
                >
                    {labels.retry}
                </button>
            </span>
        }
        .into_any(),
        "loading" => view! {
            <span data-slot="cascader-loading" class="flex w-full items-center justify-center">
                {labels.loading}
            </span>
        }
        .into_any(),
        _ => children.as_ref().map_or_else(|| labels.empty.into_any(), |children| children().into_any()),
    }
    };
    view! {
        <div {..slot.capture()} data-slot="cascader-empty" data-state=phase class=merged(EMPTY_CLASS, class)>
            {move || empty.get().then(&body)}
        </div>
    }
}

/// Zone lue par les lecteurs d'écran : niveau ouvert, résultats, limites atteintes.
#[component]
pub fn CascaderStatus(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let ctx = use_ctx();
    let slot = ElementSlot::new();
    announce(slot);
    view! {
        <div
            {..slot.capture()}
            data-slot="cascader-status"
            role="status"
            aria-live="polite"
            aria-atomic="true"
            class=merged("sr-only", class)
        >
            {move || ctx.announcement.get()}
        </div>
    }
}
