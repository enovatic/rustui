//! Colonnes et lignes à déplacer : d'après `data-grid-table-dnd.tsx` et `data-grid-table-dnd-rows.tsx` (MIT, ReUI).

use super::table::drag_table;
use super::{DataGridContext, use_data_grid};
use crate::cn;
use crate::components::button::Button;
use crate::components::generated::{ButtonSize, ButtonVariant};
use crate::drag::{
    DragArea, DragCollision, DragEvent, DragModifier, DragRect, DragSetup, DragShift, DragTexts, OverlayLook, SortItem,
    SortList, SortStrategy,
};
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Slot, body, html, num, query_all, set_style, style_of};
use crate::table::{GridColumn, GridRow};
use leptos::attr::any_attribute::AnyAttribute;
use leptos::prelude::*;
use std::sync::Arc;

/// Ce qui se déplace dans le tableau.
#[derive(Clone, Copy, Default)]
pub(super) enum Dragging {
    #[default]
    Nothing,
    Columns(SortList),
    Rows(RowDrag),
}

#[derive(Clone, Copy)]
pub(super) struct RowDrag {
    list: SortList,
    drop_indicator: bool,
    decoration: StoredValue<Option<DataGridRowDecoration>>,
}

/// Contenu posé sur une ligne pendant un déplacement : la ligne, si elle est tenue, si elle est visée.
pub type DataGridRowDecoration = Arc<dyn Fn(GridRow, bool, bool) -> Option<AnyView> + Send + Sync>;

impl Dragging {
    pub fn is_on(self) -> bool {
        !matches!(self, Self::Nothing)
    }

    pub fn column(self, id: String) -> Option<SortItem> {
        if let Self::Columns(list) = self { Some(list.item(id)) } else { None }
    }

    pub fn row(self, id: String) -> Option<SortItem> {
        let Self::Rows(rows) = self else { return None };
        let item = rows.list.item(id);
        // La poignée est dans une cellule que l'appelant compose.
        provide_context(RowGrip(item));
        Some(item)
    }
}

/// Relie une ligne ou une cellule à son élément déplaçable, si elle en a un.
pub(super) fn tracked(item: Option<SortItem>) -> Vec<AnyAttribute> {
    item.into_iter().map(|item| item.slot.capture()).collect()
}

#[derive(Clone, Copy)]
struct RowGrip(SortItem);

impl GridColumn {
    /// L'épinglage décide seul de la place d'une colonne épinglée : elle n'a pas de poignée.
    pub(super) fn can_drag(&self) -> bool {
        self.definition.movable && self.pinned().is_none()
    }
}

// ------------------------------------------------------------------ styles

/// Ajoute des propriétés à un style. Elles remplacent celles du même nom.
fn over(base: Option<String>, added: &[(&str, Option<String>)]) -> Option<String> {
    let name = |part: &str| part.split(':').next().unwrap_or_default().trim().to_string();
    let replaced = |part: &str| added.iter().any(|(own, value)| value.is_some() && *own == name(part));
    let mut style: Vec<String> =
        base.iter().flat_map(|base| base.split(';')).filter(|part| !replaced(part)).map(ToString::to_string).collect();
    style.extend(added.iter().filter_map(|(name, value)| Some(format!("{name}:{}", value.as_ref()?))));
    Some(style.join(";"))
}

fn drag_style(
    grid: DataGridContext,
    item: SortItem,
    id: StoredValue<String>,
    base: Option<String>,
    head: bool,
) -> Option<String> {
    let layout = grid.layout();
    let (width, sticky) = id.with_value(|id| {
        let spot = grid
            .spot(id, |spot| (spot.width, layout.columns_pinnable && spot.column.can_pin() && spot.pinned.is_some()));
        spot.unwrap_or_default()
    });
    let width = if layout.columns_resizable {
        let name = if head { "header" } else { "col" };
        id.with_value(|id| format!("calc(var(--{name}-{id}-size) * 1px)"))
    } else {
        format!("{}px", num(width))
    };
    let held = item.is_dragging();
    let text = |value: &str| Some(value.to_string());
    // Une cellule épinglée tient sa place par son propre style.
    let free = |value: Option<String>| value.filter(|_| !sticky);
    over(
        base,
        &[
            ("opacity", text(if held { "0.8" } else { "1" })),
            ("position", free(text("relative"))),
            ("transform", free(item.displacement().map(|displacement| displacement.translate()))),
            ("z-index", free(text(if held { "1" } else { "0" }))),
            ("transition", item.transition().map(ToString::to_string)),
            ("cursor", held.then(|| "grabbing".to_string())),
            ("white-space", head.then(|| "nowrap".to_string())),
            ("width", Some(width)),
        ],
    )
}

pub(super) fn head_drag_style(
    grid: DataGridContext,
    item: SortItem,
    id: StoredValue<String>,
    base: Option<String>,
) -> Option<String> {
    drag_style(grid, item, id, base, true)
}

pub(super) fn cell_drag_style(
    grid: DataGridContext,
    item: SortItem,
    id: StoredValue<String>,
    base: Option<String>,
) -> Option<String> {
    drag_style(grid, item, id, base, false)
}

/// La ligne tenue reste à sa place, estompée : c'est sa copie qui suit le pointeur.
///
/// Elle n'a pas de transition : dans Chrome, celle d'un `<tr>` empêche son déplacement de s'appliquer.
pub(super) fn row_drag_style(item: SortItem) -> Option<String> {
    let held = item.is_dragging();
    let when = |value: &str| held.then(|| value.to_string());
    over(
        None,
        &[
            ("transform", item.displacement().map(|displacement| displacement.css())),
            ("z-index", Some(if held { "1" } else { "0" }.to_string())),
            ("position", Some("relative".to_string())),
            ("cursor", when("grabbing")),
            ("opacity", when("0.4")),
            ("outline", when("1px dashed var(--border)")),
            ("outline-offset", when("-1px")),
        ],
    )
}

// ------------------------------------------------------------------ poignées et repères

pub(super) fn column_grip(grid: DataGridContext, item: SortItem) -> impl IntoView {
    let class = Signal::derive(move || {
        let cursor = if item.is_dragging() { "cursor-grabbing" } else { "cursor-grab active:cursor-grabbing" };
        format!("-ms-2 size-6 {cursor}")
    });
    view! {
        <Button
            size=ButtonSize::IconSm
            variant=ButtonVariant::Ghost
            class=class
            attr:aria-label=move || grid.i18n.get().drag_to_reorder
            {..item.grip()}
        >
            <Icon icon=lucide::GRIP_VERTICAL_ICON class="opacity-60 hover:opacity-100" />
        </Button>
    }
}

/// Poignée d'une ligne, à placer dans une cellule d'un `DataGridTableDndRows`.
#[component]
pub fn DataGridTableDndRowHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Garde la poignée visible mais sans effet, par exemple quand un tri décide de l'ordre.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Texte lu et affiché au survol quand la poignée est sans effet.
    #[prop(into, optional)]
    disabled_label: MaybeProp<String>,
) -> impl IntoView {
    const GRIP: &str = "size-7 cursor-grab opacity-70 hover:bg-transparent hover:opacity-100 active:cursor-grabbing";
    let grid = use_data_grid();
    let grip = use_context::<RowGrip>();
    let unavailable =
        move || disabled_label.get().unwrap_or_else(|| grid.i18n.get().reordering_unavailable.to_string());
    let label = move || {
        if disabled.get() { unavailable() } else { grid.i18n.get().drag_to_reorder_row.to_string() }
    };
    let classes = Signal::derive(move || {
        cn!(GRIP, if disabled.get() { "cursor-not-allowed" } else { "" }, class.get().unwrap_or_default())
    });
    move || match grip.filter(|_| !disabled.get()) {
        Some(RowGrip(item)) => view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=classes
                attr:aria-label={label}
                {..item.grip()}
            >
                <Icon icon=lucide::GRIP_HORIZONTAL_ICON />
            </Button>
        }
        .into_any(),
        None => view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=classes
                disabled=true
                attr:aria-label=label
                attr:title=move || disabled.get().then(unavailable)
            >
                <Icon icon=lucide::GRIP_HORIZONTAL_ICON />
            </Button>
        }
        .into_any(),
    }
}

/// Repères posés sur une ligne. Ils sont dans sa dernière cellule : une cellule de plus changerait les largeurs.
pub(super) fn row_marks(
    grid: DataGridContext,
    dragging: Dragging,
    item: SortItem,
    row: Memo<GridRow>,
    column: StoredValue<String>,
) -> impl IntoView {
    let Dragging::Rows(rows) = dragging else { return ().into_any() };
    let last = Memo::new(move |_| column.with_value(|id| grid.spot(id, |spot| spot.last)).unwrap_or(false));
    let edge = Memo::new(move |_| {
        if !rows.drop_indicator || !last.get() || item.is_dragging() || !item.is_target() {
            return None;
        }
        item.travel().map(|(active, over)| if active < over { "bottom" } else { "top" })
    });
    let decoration = move || {
        let decorate = rows.decoration.get_value().filter(|_| last.get())?;
        let content = decorate(row.get(), item.is_dragging(), item.is_over())?;
        Some(view! {
            <div
                aria-hidden="true"
                data-slot="data-grid-table-row-decoration"
                class="pointer-events-none absolute inset-0"
            >
                {content}
            </div>
        })
    };
    let indicator = move || {
        edge.get().map(|edge| {
            view! {
                <div
                    aria-hidden="true"
                    data-slot="data-grid-table-row-drop-indicator"
                    data-edge=edge
                    class="pointer-events-none absolute inset-0 z-20"
                >
                    <span class="bg-primary absolute inset-y-0 start-0 w-0.5"></span>
                </div>
            }
        })
    };
    view! {
        {decoration}
        {indicator}
    }
    .into_any()
}

// ------------------------------------------------------------------ tableaux

/// Garde le curseur « saisi » sur toute la page pendant le déplacement.
pub(super) fn grab_page(area: DragArea) {
    Effect::new(move |_| {
        if area.active.with(Option::is_none) {
            return;
        }
        for el in [body(), html()] {
            let before = leptos::web_sys::HtmlElement::style(&el).get_property_value("cursor").unwrap_or_default();
            set_style(&el, "cursor", Some("grabbing"));
            crate::overlay::dom::cleanup(move || {
                set_style(&el, "cursor", Some(&before).filter(|css| !css.is_empty()).map(String::as_str))
            });
        }
    });
}

pub(super) fn grab_class(area: DragArea) -> Signal<&'static str> {
    let held = Memo::new(move |_| area.active.with(Option::is_some));
    Signal::derive(move || if held.get() { "relative cursor-grabbing [&_*]:cursor-grabbing!" } else { "relative" })
}

/// Tableau dont les colonnes se déplacent, à la souris, au doigt ou au clavier.
///
/// L'ordre appartient au tableau : `on_drag_end` le change avec [`array_move`](crate::array_move).
#[component]
pub fn DataGridTableDnd(
    /// Colonne tenue et colonne visée, au relâchement.
    #[prop(into)]
    on_drag_end: Callback<DragEvent>,
    /// Lignes du pied, faites de `DataGridTableFootRow`.
    #[prop(into, optional)]
    footer_content: Option<ViewFn>,
    /// Annonces destinées aux lecteurs d'écran.
    #[prop(optional)]
    texts: DragTexts,
) -> impl IntoView {
    let grid = use_data_grid();
    let viewport = Slot::new();
    let keep_inside = move |shift: DragShift, held: DragRect| {
        let Some(bounds) = viewport.peek().map(|el| DragRect::of(&el)) else { return DragShift { y: 0.0, ..shift } };
        let least = bounds.left - held.left;
        let most = bounds.right() - held.left - held.width;
        DragShift { x: shift.x.max(least).min(most), y: 0.0 }
    };
    let area = DragArea::new(DragSetup {
        modifiers: vec![Arc::new(keep_inside)],
        texts,
        on_end: Some(on_drag_end),
        ..Default::default()
    });
    let order = Signal::derive(move || grid.table.column_order().get());
    let list = SortList::new(area, order, SortStrategy::Horizontal);
    view! {
        {drag_table(area, viewport, Dragging::Columns(list), footer_content)}
        {area.voice()}
    }
}

/// Ligne tenue, mesurée au départ : sa copie n'a pas de colonnes à elle et doit les recevoir.
#[derive(Clone, PartialEq)]
struct Carried {
    id: String,
    width: f64,
    height: f64,
    /// Largeur de chaque cellule, et ses marges de début et de fin.
    cells: Vec<(f64, String, String)>,
}

impl Carried {
    fn measure(viewport: Slot, id: &str) -> Option<Self> {
        let viewport = viewport.peek()?;
        viewport.query_selector("thead tr").ok().flatten()?;
        let row = query_all(&viewport, "tbody tr[data-row-id]")
            .into_iter()
            .find(|row| row.get_attribute("data-row-id").as_deref() == Some(id))?;
        // La cellule qui occupe la place libre n'a pas de contenu : la copie s'en passe.
        let cells = query_all(&row, ":scope > :not([data-slot=data-grid-table-fill-body-cell])");
        let cells: Vec<_> = cells
            .iter()
            .map(|cell| {
                let style = style_of(cell);
                let css = |name: &str| style.get_property_value(name).unwrap_or_default();
                (DragRect::of(cell).width, css("padding-inline-start"), css("padding-inline-end"))
            })
            .collect();
        Some(Self {
            id: id.to_string(),
            width: cells.iter().map(|cell| cell.0).sum(),
            height: DragRect::of(&row).height,
            cells,
        })
    }

    fn view(self, grid: DataGridContext) -> Option<AnyView> {
        let row = grid.table.row(&self.id)?;
        let columns: Vec<_> = grid.plan.with(|plan| plan.0.iter().map(|spot| spot.column.clone()).collect());
        let cell = |(at, column): (usize, GridColumn)| {
            let measured = self.cells.get(at);
            let width = measured.map_or_else(|| column.width(), |cell| cell.0);
            let class = if measured.is_some() { "truncate" } else { "truncate px-3" };
            let padding =
                measured.map(|(_, start, end)| format!("padding-inline-start:{start};padding-inline-end:{end}"));
            view! {
                <td style=format!("width:{}px", num(width))>
                    <div class=class style=padding>
                        {column.cell_content(row.clone())}
                    </div>
                </td>
            }
        };
        let cells = columns.into_iter().enumerate().map(cell).collect_view();
        let height = (self.height != 0.0).then(|| format!("height:{}px", num(self.height)));
        Some(
            view! {
                <table
                    aria-hidden="true"
                    style=format!("width:{}px;table-layout:fixed", num(self.width))
                    class="bg-background border-border pointer-events-none cursor-grabbing rounded-md border shadow-lg"
                >
                    <tbody>
                        <tr style=height class="[&>td]:p-0 [&>td]:align-middle">
                            {cells}
                        </tr>
                    </tbody>
                </table>
            }
            .into_any(),
        )
    }
}

/// Tableau dont les lignes se déplacent par leur `DataGridTableDndRowHandle`.
///
/// L'ordre appartient à l'appelant : `on_drag_end` change ses données, par exemple avec
/// [`array_move`](crate::array_move).
#[component]
pub fn DataGridTableDndRows(
    /// Ligne tenue et ligne visée, au relâchement.
    #[prop(into)]
    on_drag_end: Callback<DragEvent>,
    /// Identifiants des lignes, dans l'ordre affiché.
    #[prop(into)]
    row_ids: Signal<Vec<String>>,
    /// Lignes du pied, faites de `DataGridTableFootRow`.
    #[prop(into, optional)]
    footer_content: Option<ViewFn>,
    /// Choix de la ligne visée.
    #[prop(optional)]
    collision: DragCollision,
    /// Remplace la règle qui ne laisse la ligne bouger que verticalement. Elle reste de toute façon dans le tableau.
    #[prop(optional)]
    modifiers: Option<Vec<DragModifier>>,
    /// Façon dont les autres lignes s'écartent. Par défaut, elles ne bougent pas.
    #[prop(optional)]
    strategy: SortStrategy,
    /// Contenu posé sur chaque ligne, par exemple pour dessiner ses propres repères.
    #[prop(optional)]
    row_decoration: Option<DataGridRowDecoration>,
    /// Montre de quel côté de la ligne visée celle qu'on tient sera posée.
    #[prop(default = true)]
    drop_indicator: bool,
    #[prop(into, optional)] on_drag_start: Option<Callback<String>>,
    #[prop(into, optional)] on_drag_move: Option<Callback<DragEvent>>,
    #[prop(into, optional)] on_drag_over: Option<Callback<DragEvent>>,
    #[prop(into, optional)] on_drag_cancel: Option<Callback<DragEvent>>,
    /// Annonces destinées aux lecteurs d'écran.
    #[prop(optional)]
    texts: DragTexts,
) -> impl IntoView {
    let grid = use_data_grid();
    let viewport = Slot::new();
    let carried = RwSignal::new(None::<Carried>);
    let free = modifiers.is_some();
    let keep_inside = move |shift: DragShift, held: DragRect| {
        let Some(bounds) = viewport.peek().map(|el| DragRect::of(&el)) else { return shift };
        let y = shift.y.min(bounds.bottom() - held.bottom()).max(bounds.top - held.top);
        let x = if free { shift.x } else { shift.x.min(bounds.right() - held.right()).max(bounds.left - held.left) };
        DragShift { x, y }
    };
    let vertical: DragModifier = Arc::new(|shift, _| DragShift { x: 0.0, ..shift });
    let mut modifiers = modifiers.unwrap_or_else(|| vec![vertical]);
    modifiers.push(Arc::new(keep_inside));
    let start = move |id: String| {
        carried.set(Carried::measure(viewport, &id));
        if let Some(on_drag_start) = on_drag_start {
            on_drag_start.run(id);
        }
    };
    let area = DragArea::new(DragSetup {
        collision,
        modifiers,
        texts,
        on_start: Some(Callback::new(start)),
        on_move: on_drag_move,
        on_over: on_drag_over,
        on_end: Some(on_drag_end),
        on_cancel: on_drag_cancel,
        ..Default::default()
    });
    let list = SortList::new(area, row_ids, strategy);
    let rows = RowDrag { list, drop_indicator, decoration: StoredValue::new(row_decoration) };
    let look = OverlayLook::default();
    area.overlay(look, move |_| carried.get_untracked().and_then(|carried| carried.view(grid)).into_any());
    view! {
        {drag_table(area, viewport, Dragging::Rows(rows), footer_content)}
        {area.voice()}
    }
}
