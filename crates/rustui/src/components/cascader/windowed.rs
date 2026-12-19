//! Rendu fenêtré d'un niveau : seules les lignes visibles, plus une marge, sont dans le document.

use std::collections::HashMap;

use leptos::{html, prelude::*};
use web_sys::wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{HtmlElement, ResizeObserver, ResizeObserverEntry};

use super::item::{CascaderItem, CascaderItems};
use super::{CascaderMode, Ctx, use_ctx};
use crate::overlay::dom::{css, hold, listen, microtask, num, px, query_all, set_scroll, style_of};

/// À la place de [`CascaderItems`] dans une [`super::CascaderList`] : identique sous le seuil de
/// `virtualize_threshold` lignes, fenêtré au-delà, sans changer le clavier, la recherche ni les lignes.
#[component]
pub fn CascaderVirtualItems(
    /// Hauteur estimée d'une ligne pas encore mesurée, à la place de celle du sélecteur.
    #[prop(optional)]
    estimate_size: Option<f64>,
    /// Lignes rendues en plus de part et d'autre, à la place de celles du sélecteur.
    #[prop(optional)]
    overscan: Option<usize>,
) -> impl IntoView {
    let ctx = use_ctx();
    // Après le rendu serveur seulement : le HTML initial reste la liste entière.
    Effect::new(move |_| {
        ctx.virtual_renderers.update(|count| *count += 1);
        on_cleanup(move || {
            ctx.virtual_renderers.try_update(|count| *count = count.saturating_sub(1));
        });
    });
    let estimate = estimate_size.unwrap_or(ctx.estimate_row_size);
    let overscan = overscan.unwrap_or(ctx.overscan);
    move || {
        if ctx.virtualized.get() {
            view! { <VirtualRows estimate=estimate overscan=overscan /> }.into_any()
        } else {
            view! { <CascaderItems /> }.into_any()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Gutter {
    block: f64,
    inline: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Start,
    End,
}

/// Valeur de la ligne d'un rang, qui sert de clé à sa mesure.
fn key_at(ctx: Ctx, at: usize) -> Option<String> {
    if ctx.mode == CascaderMode::Tree {
        ctx.tree_rows.with_untracked(|rows| rows.0.get(at).map(|row| row.node.value.clone()))
    } else {
        ctx.rendered.with_untracked(|rows| rows.0.get(at).map(|node| node.value.clone()))
    }
}

/// Plus proche début inférieur ou égal à `value`, comme `findNearestBinarySearch` de TanStack Virtual.
fn nearest(starts: &[f64], last: usize, value: f64) -> usize {
    let (mut low, mut high) = (0isize, last as isize);
    while low <= high {
        let middle = (low + high) / 2;
        let current = starts[middle as usize];
        if current < value {
            low = middle + 1;
        } else if current > value {
            high = middle - 1;
        } else {
            return middle as usize;
        }
    }
    if low > 0 { low as usize - 1 } else { 0 }
}

#[component]
fn VirtualRows(estimate: f64, overscan: usize) -> impl IntoView {
    let ctx = use_ctx();
    let tree = ctx.mode == CascaderMode::Tree;
    let count =
        Memo::new(
            move |_| {
                if tree { ctx.tree_rows.with(|rows| rows.0.len()) } else { ctx.rendered.with(|rows| rows.0.len()) }
            },
        );
    let sizes = RwSignal::new(HashMap::<String, f64>::new());
    // Début de chaque ligne, puis la fin de la dernière.
    let starts = Memo::new(move |_| {
        let size_of = |sizes: &HashMap<String, f64>, value: &str| sizes.get(value).copied().unwrap_or(estimate);
        let mut starts = vec![0.0];
        sizes.with(|sizes| {
            let mut push = |value: &str| starts.push(starts.last().copied().unwrap_or(0.0) + size_of(sizes, value));
            if tree {
                ctx.tree_rows.with(|rows| rows.0.iter().for_each(|row| push(&row.node.value)));
            } else {
                ctx.rendered.with(|rows| rows.0.iter().for_each(|node| push(&node.value)));
            }
        });
        starts
    });
    let total = Memo::new(move |_| starts.with(|starts| starts.last().copied().unwrap_or(0.0)));
    let (offset, viewport) = (RwSignal::new(0.0), RwSignal::new(0.0));
    let gutter = RwSignal::new(Gutter::default());
    let active = Memo::new(move |_| ctx.combobox.list.active.get().filter(|&at| at < count.get()));
    let scroller = StoredValue::new_local(None::<HtmlElement>);
    let ready = RwSignal::new(false);
    let content = StoredValue::new_local(None::<HtmlElement>);
    // Défilement demandé vers une ligne, réimposé jusqu'à ce que la position tienne :
    // (ligne, bord, images stables, images écoulées).
    let pending = StoredValue::new(None::<(usize, Edge, u32, u32)>);
    // Dernière position écrite par la commande.
    let written = StoredValue::new(None::<f64>);

    let indexes = Memo::new(move |_| {
        let (count, size, at) = (count.get(), viewport.get(), offset.get());
        if count == 0 || size <= 0.0 {
            return Vec::new();
        }
        let last = count - 1;
        let (start, end) = starts.with(|starts| {
            let start = nearest(starts, last, at);
            let mut end = start;
            while end < last && starts[end + 1] < at + size {
                end += 1;
            }
            (start, end)
        });
        let mut rows: Vec<usize> = (start.saturating_sub(overscan)..=(end + overscan).min(last)).collect();
        if let Some(active) = active.get()
            && !rows.contains(&active)
        {
            rows.push(active);
            rows.sort_unstable();
        }
        rows
    });

    let max_offset = move |el: &HtmlElement| (el.scroll_height() - el.client_height()).max(0) as f64;
    let target_of = move |at: usize, edge: Edge| -> Option<f64> {
        let el = scroller.get_value()?;
        let (start, end) = starts.with_untracked(|starts| (starts[at], starts[at + 1]));
        let size = viewport.get_untracked();
        let max = max_offset(&el);
        let fits = size <= 0.0 || end - start <= size;
        let to = if edge == Edge::End && fits {
            if at + 1 == count.get_untracked() {
                let to = max;
                if to >= end { end - size } else { to }
            } else {
                end - size
            }
        } else {
            start
        };
        Some(to.min(max).max(0.0))
    };
    // Une autre demande de défilement (celle de la navigation, par exemple) ne l'emporte pas
    // tant que la commande est en cours.
    let enforce = move || -> bool {
        let Some((at, edge, _, _)) = pending.get_value() else { return false };
        let (Some(el), Some(to)) = (scroller.get_value(), target_of(at, edge)) else { return false };
        let off = (el.scroll_top() as f64 - to).abs() > 0.5;
        if off {
            set_scroll(&el, to);
            written.set_value(Some(el.scroll_top() as f64));
        }
        off
    };
    fn settle(pending: StoredValue<Option<(usize, Edge, u32, u32)>>, enforce: impl Fn() -> bool + Copy + 'static) {
        let Some((at, edge, stable, frames)) = pending.get_value() else { return };
        let stable = if enforce() { 0 } else { stable + 1 };
        if stable >= 2 || frames >= 60 {
            pending.set_value(None);
            return;
        }
        pending.set_value(Some((at, edge, stable, frames + 1)));
        request_animation_frame(move || settle(pending, enforce));
    }
    // `scrollToIndex(active, { align: "auto" })`.
    Effect::new(move |_| {
        count.track();
        ready.track();
        let Some(at) = active.get() else { return };
        let Some(el) = scroller.get_value() else { return };
        let (start, end) = starts.with_untracked(|starts| (starts[at], starts[at + 1]));
        // La position connue est celle du dernier évènement de défilement, pas celle du moment.
        let (from, size) = (offset.get_untracked(), viewport.get_untracked());
        let larger = size > 0.0 && end - start > size;
        let edge = if larger && start <= from && end >= from + size {
            return;
        } else if end >= from + size {
            Edge::End
        } else if start <= from {
            Edge::Start
        } else {
            return;
        };
        let running = pending.with_value(Option::is_some);
        pending.set_value(Some((at, edge, 0, 0)));
        if let Some(to) = target_of(at, edge) {
            set_scroll(&el, to);
            written.set_value(Some(el.scroll_top() as f64));
        }
        if !running {
            request_animation_frame(move || settle(pending, enforce));
        }
    });

    // Mesure d'une ligne rendue ; une ligne au-dessus de la vue qui change de taille décale la vue d'autant.
    let measure = move |el: &HtmlElement, height: f64| {
        let Some(at) = el.get_attribute("data-index").and_then(|at| at.parse::<usize>().ok()) else { return };
        let Some(key) = key_at(ctx, at) else { return };
        let before = sizes.with_untracked(|sizes| sizes.get(&key).copied().unwrap_or(estimate));
        if before == height {
            return;
        }
        let start = starts.with_untracked(|starts| starts.get(at).copied().unwrap_or(0.0));
        sizes.update(|sizes| {
            sizes.insert(key, height);
        });
        if let Some(scroller) = scroller.get_value()
            && pending.with_value(Option::is_none)
            && start < scroller.scroll_top() as f64
        {
            set_scroll(&scroller, scroller.scroll_top() as f64 + height - before);
        }
    };
    let observer = StoredValue::new_local(None::<ResizeObserver>);
    let spacer = NodeRef::<html::Div>::new();
    spacer.on_load(move |spacer| {
        let Some(list) = spacer.parent_element().and_then(|el| el.dyn_into::<HtmlElement>().ok()) else { return };
        let styles = style_of(&list);
        let inline = match css(&styles, "padding-inline-start") {
            value if value.is_empty() => css(&styles, "padding-left"),
            value => value,
        };
        gutter.set(Gutter { block: px(&css(&styles, "padding-top")), inline: px(&inline) });
        let el = list
            .closest("[data-slot=\"scroll-area-viewport\"]")
            .ok()
            .flatten()
            .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            .unwrap_or_else(|| list.clone());
        content.set_value(Some(list));
        let read = {
            let el = el.clone();
            move || {
                viewport.set(el.client_height() as f64);
                offset.set(el.scroll_top() as f64);
            }
        };
        read();
        let on_scroll = {
            let el = el.clone();
            move |_: web_sys::Event| {
                // Une position venue d'ailleurs pendant la commande est corrigée avant d'être rendue.
                let foreign = written.get_value().is_none_or(|at| (el.scroll_top() as f64 - at).abs() > 0.5);
                if foreign {
                    enforce();
                }
                offset.set(el.scroll_top() as f64);
            }
        };
        hold(listen(&el, "scroll", false, on_scroll));
        let resized = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            for entry in entries.iter() {
                let entry: ResizeObserverEntry = entry.unchecked_into();
                let Ok(target) = entry.target().dyn_into::<HtmlElement>() else { continue };
                if scroller.with_value(|el| el.as_ref() == Some(&target)) {
                    viewport.set(target.client_height() as f64);
                } else if target.is_connected() {
                    // Taille de mise en page : l'animation d'ouverture met la surface à l'échelle.
                    measure(&target, target.offset_height() as f64);
                }
            }
        });
        if let Ok(ro) = ResizeObserver::new(resized.as_ref().unchecked_ref()) {
            ro.observe(&el);
            observer.set_value(Some(ro.clone()));
            hold((ro, resized));
        }
        scroller.set_value(Some(el));
        ready.set(true);
    });
    on_cleanup(move || {
        if let Some(ro) = observer.try_get_value().flatten() {
            ro.disconnect();
        }
    });
    // Chaque ligne montée est mesurée tout de suite, puis suivie.
    let measure_new = move || {
        let (Some(list), Some(ro)) = (content.get_value(), observer.get_value()) else { return };
        let seen = JsValue::from_str("__cascaderMeasured");
        for row in query_all(&list, ":scope > [data-index]") {
            if js_sys::Reflect::has(&row, &seen).unwrap_or(false) {
                continue;
            }
            let _ = js_sys::Reflect::set(&row, &seen, &true.into());
            measure(&row, row.offset_height() as f64);
            ro.observe(&row);
        }
    };
    // Après l'insertion des lignes de la nouvelle fenêtre.
    Effect::new(move |_| {
        indexes.track();
        microtask(measure_new);
    });

    let row_view = move |at: usize| {
        let style = Signal::derive(move || {
            let start = starts.with(|starts| starts.get(at).copied().unwrap_or(0.0));
            let Gutter { block, inline } = gutter.get();
            format!(
                "position: absolute; top: 0px; inset-inline: {}px; transform: translateY({}px);",
                num(inline),
                num(start + block)
            )
        });
        if tree {
            let row = ctx.tree_rows.with_untracked(|rows| rows.0.get(at).cloned());
            row.map(|row| {
                view! {
                    <CascaderItem
                        node=(*row.node).clone()
                        depth=row.depth
                        expanded=row.expanded
                        set_size=row.set_size
                        pos_in_set=row.pos_in_set
                        index=at
                        row_style=style
                    />
                }
            })
            .into_any()
        } else {
            let node = ctx.rendered.with_untracked(|rows| rows.0.get(at).cloned());
            let show_path = ctx.deep.with_untracked(Option::is_some);
            let size = count.get_untracked();
            node.map(|node| {
                view! {
                    <CascaderItem
                        node=(*node).clone()
                        show_path=show_path
                        set_size=size
                        pos_in_set=at + 1
                        index=at
                        row_style=style
                    />
                }
            })
            .into_any()
        }
    };

    view! {
        <div
            node_ref=spacer
            role="presentation"
            data-slot="cascader-virtual-spacer"
            style=move || format!("height: {}px;", num(total.get()))
        ></div>
        <For
            each=move || indexes.get()
            key=move |&at| (at, key_at(ctx, at), count.get_untracked())
            children=row_view
        />
    }
}
