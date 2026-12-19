//! Infobulle d'un graphique et son curseur, d'après Recharts et shadcn/ui (MIT).

use super::container::{ChartConfig, ChartEntry};
use super::layout::{Area, Layout, PolarBox, band};
use super::paint::{ChartPaint, ChartPart};
use super::path::{BarRadius, CurveType, Point, SectorShape, line, polar, rectangle};
use super::surface::{Chart, ChartView, Kind, layer};
use super::value::{ChartRow, ChartValue, js, round4};
use crate::cn;
use crate::number::NumberFormat;
use crate::overlay::dom::observe_size;
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use leptos::svg;

/// Valeur montrée dans l'infobulle.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartTooltipItem {
    /// Nom de la série, ou de la part d'un camembert.
    pub name: String,
    pub value: ChartValue,
    pub data_key: String,
    /// Couleur de la série.
    pub color: String,
    /// Ligne de données d'où vient la valeur.
    pub row: ChartRow,
    pub(crate) shown: bool,
}

/// Réglage de la série ou de la part que désigne `key`, cherché dans l'élément puis dans sa ligne.
pub(crate) fn entry_of<'a>(
    config: &'a ChartConfig,
    own: impl Fn(&str) -> Option<String>,
    row: &ChartRow,
    key: &str,
) -> Option<&'a ChartEntry> {
    let named = own(key).or_else(|| row.text(key));
    named.and_then(|name| config.get(&name)).or_else(|| config.get(key))
}

impl ChartTooltipItem {
    fn entry<'a>(&self, config: &'a ChartConfig, key: &str) -> Option<&'a ChartEntry> {
        let own = |key: &str| match key {
            "name" => Some(self.name.clone()),
            "dataKey" => Some(self.data_key.clone()),
            "color" | "fill" if !self.color.is_empty() => Some(self.color.clone()),
            _ => None,
        };
        entry_of(config, own, &self.row, key)
    }
}

#[derive(Clone, Copy)]
struct Bubble {
    items: Memo<Vec<ChartTooltipItem>>,
    label: Memo<Option<ChartValue>>,
}

/// Valeurs sous la souris.
fn items(chart: Chart) -> Vec<ChartTooltipItem> {
    let Some(active) = chart.active.get() else { return vec![] };
    let series = chart.series.get();
    if chart.is_item_based() {
        let found = || {
            let (id, sectors) = chart.sectors(active.item)?;
            let sector = sectors.into_iter().nth(active.index?)?;
            let one = series.iter().find(|one| one.id == id)?;
            Some(ChartTooltipItem {
                name: sector.name.to_string(),
                color: sector.row.text("fill").or(one.color.clone()).unwrap_or_default(),
                value: sector.value,
                data_key: one.key.clone(),
                row: sector.row,
                shown: one.in_tooltip,
            })
        };
        return found().into_iter().collect();
    }
    let Some(row) = chart.active_row() else { return vec![] };
    let visible = series.into_iter().filter(|one| !one.hide.get());
    let items = visible.map(|one| ChartTooltipItem {
        name: one.name.unwrap_or_else(|| one.key.clone()),
        value: row.get(&one.key),
        data_key: one.key,
        color: one.color.unwrap_or_default(),
        row: row.clone(),
        shown: one.in_tooltip,
    });
    items.filter(|item| !item.value.is_empty()).collect()
}

/// Infobulle qui suit la souris, le doigt ou les flèches du clavier.
///
/// ```ignore
/// <ChartTooltip cursor=false>
///     <ChartTooltipContent indicator=ChartIndicator::Line />
/// </ChartTooltip>
/// ```
#[component]
pub fn ChartTooltip(
    /// Repère dessiné sous la bulle : une bande derrière les barres, un trait ailleurs.
    #[prop(into, default = true.into())]
    cursor: ChartPart,
    /// Ouvre la bulle sur une ligne tant que la souris n'est pas venue.
    #[prop(into, optional)]
    default_index: Option<usize>,
    /// Écart avec le point visé, en pixels.
    #[prop(into, default = 10.0)]
    offset: f64,
    /// Contenu, en général [`ChartTooltipContent`].
    children: ChildrenFn,
) -> impl IntoView {
    let chart = Chart::expect("ChartTooltip");
    chart.default_index.set(default_index);
    let items = Memo::new(move |_| items(chart));
    let open = Memo::new(move |_| items.with(|items| !items.is_empty()));
    let label = Memo::new(move |_| chart.active_label());
    let at = Memo::new(move |_| chart.active_point());

    // Échap referme la bulle jusqu'à ce qu'elle se déplace.
    let dismissed = RwSignal::new(None::<Option<Point>>);
    let shown = Memo::new(move |_| open.get() && dismissed.get() != Some(at.get()));
    let keys = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            dismissed.set(Some(at.get_untracked()));
        }
    });
    on_cleanup(move || keys.remove());
    Effect::new(move || {
        let at = at.get();
        if dismissed.get_untracked().is_some_and(|dismissed| dismissed != at) {
            dismissed.set(None);
        }
    });

    chart.draw(layer::PAGE, move || {
        provide_context(Bubble { items, label });
        let node = NodeRef::<leptos::html::Div>::new();
        let size = RwSignal::new([0.0; 2]);
        Effect::new(move || {
            let Some(node) = node.get() else { return };
            let el = node.clone();
            observe_size(&node, move || {
                let rect = el.get_bounding_client_rect();
                let now = [rect.width(), rect.height()];
                let [width, height] = size.get_untracked();
                if (now[0] - width).abs() > 1.0 || (now[1] - height).abs() > 1.0 {
                    size.set(now);
                }
            });
        });
        let place = Memo::new(move |_| {
            let ([width, height], at) = (size.get(), at.get()?);
            let Area { left, top, width: wide, height: high } = chart.place.with(|place| place.area);
            let fit = |at: f64, size: f64, from: f64, long: f64| {
                let near = at + offset;
                let side = if near + size > from + long { at - size - offset.max(0.0) } else { near };
                side.max(from)
            };
            (open.get() && width > 0.0 && height > 0.0)
                .then(|| (fit(at.x, width, left, wide), fit(at.y, height, top, high), at))
        });
        let class = move || {
            let base = "recharts-tooltip-wrapper";
            let Some((x, y, at)) = place.get() else { return base.to_string() };
            let across = if x >= at.x { "right" } else { "left" };
            let down = if y >= at.y { "bottom" } else { "top" };
            format!("{base} {base}-{across} {base}-{down}")
        };
        let style = move || {
            let seen = if shown.get() { "visible" } else { "hidden" };
            let glide = if open.get() { "transition:transform 400ms ease;" } else { "" };
            let moved = place.get().map(|(x, y, _)| format!("transform:translate({}px, {}px);", js(x), js(y)));
            let moved = moved.unwrap_or_default();
            format!("visibility:{seen};{glide}{moved}pointer-events:none;position:absolute;top:0;left:0")
        };
        let children = children.clone();
        let content = move || open.get().then(|| children());
        view! {
            <div
                node_ref=node
                class=class
                style=style
                tabindex="-1"
                {..custom_attribute("xmlns", "http://www.w3.org/1999/xhtml")}
            >
                {content}
            </div>
        }
        .into_any()
    });
    draw_cursor(chart, cursor);
}

/// Repère dessiné sur l'axe, sous la bulle.
fn draw_cursor(chart: Chart, cursor: ChartPart) {
    let Some(own) = cursor.paint().cloned().filter(|_| !chart.is_item_based()) else { return };
    let layer = if chart.kind == Kind::Bar { layer::CURSOR_BAND } else { layer::CURSOR_LINE };
    let layout = chart.spec.with_untracked(|spec| spec.layout);
    chart.draw(layer, move || {
        let own = own.clone();
        let drawn = move || {
            let active = chart.active.get()?;
            let Point { x, y } = chart.active_point()?;
            let (area, circle) = chart.place.with(|place| (place.area, place.polar));
            let Area { left, top, width, height } = area;
            let base = ChartPaint::new().stroke("#ccc").attr("pointer-events", "none");
            let base = base.attr("width", width).attr("height", height);
            if chart.kind == Kind::Bar {
                let main = usize::from(layout == Layout::Vertical);
                let band = chart.place.with(|place| place.axes[main].as_ref().and_then(|axis| band(axis, false)))?;
                let [x, y, width, height] = if main == 0 {
                    [x - band / 2.0, top + 0.5, band, height - 1.0]
                } else {
                    [left + 0.5, y - band / 2.0, width - 1.0, band]
                };
                if width == 0.0 || height == 0.0 {
                    return None;
                }
                let paint = base.stroke("none").fill("#ccc").merge(&own);
                let paint = paint.attr("x", round4(x)).attr("y", round4(y));
                let paint = paint.attr("width", round4(width)).attr("height", round4(height)).attr("radius", 0);
                let paint = paint.attr("class", "recharts-rectangle recharts-tooltip-cursor");
                let d = rectangle(x, y, width, height, BarRadius::default());
                return Some(svg::path().add_any_attr(paint.attr("d", d)));
            }
            let PolarBox { cx, cy, inner_radius, outer_radius, start_angle, end_angle } = circle;
            let points = match layout {
                Layout::Horizontal => [Point { x, y: top }, Point { x, y: top + height }],
                Layout::Vertical => [Point { x: left, y }, Point { x: left + width, y }],
                Layout::Centric => {
                    let [_, angle] = active.turn?;
                    [polar(cx, cy, inner_radius, angle), polar(cx, cy, outer_radius, angle)]
                }
                Layout::Radial => {
                    let [radius, _] = active.turn?;
                    let shape = SectorShape {
                        cx,
                        cy,
                        inner_radius: radius,
                        outer_radius: radius,
                        start_angle,
                        end_angle,
                        corner_radius: 0.0,
                    };
                    let paint = base.merge(&own).attr("cx", cx).attr("cy", cy);
                    let paint = paint.attr("class", "recharts-sector recharts-tooltip-cursor");
                    return Some(svg::path().add_any_attr(paint.attr("d", shape.path()?)));
                }
            };
            let paint = base.merge(&own).attr("class", "recharts-curve recharts-tooltip-cursor");
            let d = line(CurveType::Linear, false, &points.map(Some), false);
            Some(svg::path().add_any_attr(paint.attr("d", d)))
        };
        drawn.into_any()
    });
}

/// Repère de couleur devant une valeur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartIndicator {
    #[default]
    Dot,
    Line,
    Dashed,
}

/// Contenu par défaut d'une infobulle : le libellé de l'axe, puis une ligne par série.
#[component]
pub fn ChartTooltipContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] indicator: ChartIndicator,
    #[prop(optional)] hide_label: bool,
    #[prop(optional)] hide_indicator: bool,
    /// Couleur commune à tous les repères.
    #[prop(into, optional)]
    color: Option<String>,
    /// Clé qui nomme chaque valeur : une case de la ligne, dont le contenu est cherché dans la configuration.
    #[prop(into, optional)]
    name_key: Option<String>,
    /// Même chose pour le titre.
    #[prop(into, optional)]
    label_key: Option<String>,
    #[prop(into, optional)] label_class: String,
    /// Dessin du titre.
    #[prop(into, optional)]
    label_formatter: Option<ChartView<String>>,
    /// Dessin d'une valeur, à la place de la ligne habituelle.
    #[prop(into, optional)]
    formatter: Option<ChartView<ChartTooltipItem>>,
) -> impl IntoView {
    let Bubble { items, label } = expect_context();
    let config = use_context::<ChartConfig>().unwrap_or_default();

    let title_config = config.clone();
    let title = move || {
        let items = items.get();
        let first = items.first().filter(|_| !hide_label)?;
        let key = label_key.as_ref().unwrap_or(&first.data_key);
        let text = match label.get() {
            Some(ChartValue::Text(text)) if label_key.is_none() => {
                Some(title_config.label(&text).map_or_else(|| text.to_string(), str::to_string))
            }
            _ => first.entry(&title_config, key).and_then(ChartEntry::name).map(str::to_string),
        };
        let class = cn!("font-medium", label_class.as_str());
        if let Some(formatter) = &label_formatter {
            return Some(view! { <div class=class>{formatter.draw(text.unwrap_or_default())}</div> }.into_any());
        }
        let text = text.filter(|text| !text.is_empty())?;
        Some(view! { <div class=class>{text}</div> }.into_any())
    };
    let nested = Memo::new(move |_| items.read().len() == 1 && indicator != ChartIndicator::Dot);

    let inner_title = title.clone();
    let rows = move || {
        let nested = nested.get();
        let rows = items.get().into_iter().filter(|item| item.shown).map(|item| {
            let content = match formatter.as_ref().filter(|_| !item.name.is_empty()) {
                Some(formatter) => formatter.draw(item),
                None => {
                    let entry = item.entry(&config, name_key.as_ref().unwrap_or(&item.name));
                    let color = color.clone().or_else(|| item.row.text("fill")).unwrap_or_else(|| item.color.clone());
                    let mark = entry.and_then(ChartEntry::drawn_icon).or_else(|| {
                        let class = cn!(
                            "shrink-0 rounded-[2px] border-(--color-border) bg-(--color-bg)",
                            match indicator {
                                ChartIndicator::Dot => "h-2.5 w-2.5",
                                ChartIndicator::Line => "w-1",
                                ChartIndicator::Dashed => "w-0 border-[1.5px] border-dashed bg-transparent",
                            },
                            if nested && indicator == ChartIndicator::Dashed { "my-0.5" } else { "" }
                        );
                        let style = format!("--color-bg:{color};--color-border:{color}");
                        (!hide_indicator).then(|| view! { <div class=class style=style></div> }.into_any())
                    });
                    let name = entry.and_then(ChartEntry::name).map_or_else(|| item.name.clone(), str::to_string);
                    let value = match &item.value {
                        ChartValue::Number(n) => NumberFormat::default().format(*n, "en-US"),
                        value => value.to_string(),
                    };
                    let align = if nested { "items-end" } else { "items-center" };
                    let title = nested.then(|| inner_title.clone());
                    view! {
                        {mark}
                        <div class=cn!("flex flex-1 justify-between leading-none", align)>
                            <div class="grid gap-1.5">
                                {title} <span class="text-muted-foreground">{name}</span>
                            </div>
                            <span class="font-mono font-medium text-foreground tabular-nums">{value}</span>
                        </div>
                    }
                    .into_any()
                }
            };
            let class = cn!(
                "flex w-full flex-wrap items-stretch gap-2 [&>svg]:h-2.5 [&>svg]:w-2.5 [&>svg]:text-muted-foreground",
                if indicator == ChartIndicator::Dot { "items-center" } else { "" }
            );
            view! { <div class=class>{content}</div> }
        });
        rows.collect_view()
    };
    let title = move || (!nested.get()).then(|| title.clone());
    view! {
        <div class=move || cn!("cn-chart-tooltip grid min-w-32 items-start", class.get().unwrap_or_default())>
            {title} <div class="grid gap-1.5">{rows}</div>
        </div>
    }
}
