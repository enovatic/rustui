//! Légende d'un graphique, d'après Recharts et shadcn/ui (MIT).

use super::container::{ChartConfig, ChartEntry};
use super::layout::{Drawn, LegendRoom};
use super::surface::{Chart, Kind, layer};
use super::tooltip::entry_of;
use super::value::{ChartRow, js};
use crate::cn;
use crate::overlay::dom::observe_size;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
struct Item {
    /// Nom qui range les entrées.
    value: String,
    data_key: Option<String>,
    color: String,
    row: ChartRow,
    shown: bool,
}

#[derive(Clone, Copy)]
struct Legend {
    items: Memo<Vec<Item>>,
    top: bool,
}

/// Entrées de la légende : une par part ou par barre radiale, sinon une par série.
fn items(chart: Chart) -> Vec<Item> {
    let mut items: Vec<Item> = vec![];
    for one in chart.series.get() {
        let own = one.color.clone().unwrap_or_default();
        if matches!(chart.kind, Kind::Pie | Kind::RadialBar) {
            let Some(Drawn::Sectors(sectors)) = chart.drawn_now(one.id) else { continue };
            items.extend(sectors.into_iter().map(|sector| Item {
                value: sector.name.to_string(),
                data_key: None,
                color: sector.row.text("fill").unwrap_or_else(|| own.clone()),
                row: sector.row,
                shown: one.in_legend,
            }));
            continue;
        }
        items.push(Item {
            value: one.name.unwrap_or_else(|| one.key.clone()),
            data_key: Some(one.key),
            color: own,
            row: ChartRow::default(),
            shown: one.in_legend,
        });
    }
    items.sort_by(|a, b| a.value.cmp(&b.value));
    items
}

/// Légende, sous le graphique ou au-dessus. Elle réserve sa place dans le dessin.
#[component]
pub fn ChartLegend(
    /// Place la légende en haut.
    #[prop(optional)]
    top: bool,
    /// Contenu, en général [`ChartLegendContent`].
    children: Children,
) -> impl IntoView {
    let chart = Chart::expect("ChartLegend");
    let items = Memo::new(move |_| items(chart));
    let children = Arc::new(Mutex::new(Some(children)));
    let legend = chart.legend;
    on_cleanup(move || {
        legend.try_set(None);
    });
    chart.draw(layer::PAGE, move || {
        provide_context(Legend { items, top });
        let node = NodeRef::<leptos::html::Div>::new();
        Effect::new(move || {
            let Some(node) = node.get() else { return };
            let node: HtmlElement = node.unchecked_into();
            let seen = node.clone();
            let measure = move || {
                let height = seen.get_bounding_client_rect().height();
                if legend.get_untracked().is_none_or(|room| (room.height - height).abs() > 1.0) {
                    legend.set(Some(LegendRoom { top, height }));
                }
            };
            measure();
            observe_size(&node, measure);
        });
        let style = move || {
            let (width, margin) = chart.spec.with(|spec| (spec.width, spec.margin));
            let (side, edge) = if top { ("top", margin.top) } else { ("bottom", margin.bottom) };
            let (width, left, edge) = (js(width - margin.left - margin.right), js(margin.left), js(edge));
            format!("position:absolute;width:{width}px;height:auto;left:{left}px;{side}:{edge}px")
        };
        let content = children.lock().ok().and_then(|mut children| children.take()).map(|children| children());
        view! { <div node_ref=node class="recharts-legend-wrapper" style=style>{content}</div> }.into_any()
    });
}

/// Contenu par défaut d'une légende : une pastille de couleur et un libellé par série.
#[component]
pub fn ChartLegendContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Montre la pastille même si la série a une icône.
    #[prop(optional)]
    hide_icon: bool,
    /// Clé qui nomme chaque entrée : une case de la ligne, dont le contenu est cherché dans la configuration.
    #[prop(into, optional)]
    name_key: Option<String>,
) -> impl IntoView {
    let Legend { items, top } = expect_context();
    let config = use_context::<ChartConfig>().unwrap_or_default();
    move || {
        let items = items.get();
        if items.is_empty() {
            return None;
        }
        let entries = items.iter().filter(|item| item.shown).map(|item| {
            let key = name_key.as_ref().or(item.data_key.as_ref()).map_or("value", String::as_str);
            let own = |key: &str| match key {
                "value" => Some(item.value.clone()),
                "dataKey" => item.data_key.clone(),
                "color" => Some(item.color.clone()),
                _ => None,
            };
            let entry = entry_of(&config, own, &item.row, key);
            let mark = entry.and_then(ChartEntry::drawn_icon).filter(|_| !hide_icon).unwrap_or_else(|| {
                let color = item.color.clone();
                view! { <div class="h-2 w-2 shrink-0 rounded-[2px]" style:background-color=color></div> }.into_any()
            });
            let name = entry.and_then(ChartEntry::name).map(str::to_string);
            view! {
                <div class="flex items-center gap-1.5 [&>svg]:h-3 [&>svg]:w-3 [&>svg]:text-muted-foreground">
                    {mark} {name}
                </div>
            }
        });
        let entries = entries.collect_view();
        let room = if top { "pb-3" } else { "pt-3" };
        let class = cn!("flex items-center justify-center gap-4", room, class.get().unwrap_or_default());
        Some(view! { <div class=class>{entries}</div> })
    }
}
