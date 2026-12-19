//! Aspect des colonnes : largeur, épinglage et bordures.

use super::sizing::fill_column;
use super::{DataGridContext, DataGridLayout, DataGridWidth, Spot};
use crate::overlay::dom::num;
use crate::table::PinSide;
use crate::tw_merge;
use leptos::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Réunit les classes retenues, la dernière l'emportant en cas de conflit.
pub(super) fn classes(parts: &[(bool, &str)]) -> String {
    let kept: Vec<&str> = parts.iter().filter(|(on, _)| *on).map(|(_, class)| *class).collect();
    tw_merge(&kept.join(" "))
}

/// Traits et fonds d'une cellule sélectionnable. Le contour est peint par `::before`, qui déborde d'un pixel pour
/// recouvrir les traits du tableau, sauf contre ses bords et contre une colonne épinglée.
const SHEET_CELL: &str = "relative select-none data-[cell-selected]:bg-primary/4 data-[cell-selected]:data-pinned:bg-[color-mix(in_oklab,var(--primary)_4%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))] data-[cell-focused]:bg-transparent! data-[cell-focused]:data-pinned:bg-[color:var(--data-grid-surface,var(--data-grid-card-surface,var(--background)))]! data-[cell-selected]:before:pointer-events-none data-[cell-selected]:before:absolute data-[cell-selected]:before:top-[var(--data-grid-overlay-top,-1px)] data-[cell-selected]:before:start-[var(--data-grid-overlay-start,-1px)] data-[cell-selected]:before:end-[var(--data-grid-overlay-end,-1px)] data-[cell-selected]:before:bottom-[var(--data-grid-overlay-bottom,-1px)] data-[cell-selected]:before:border-primary data-[cell-selected]:before:content-[''] data-[cell-focused]:before:pointer-events-none data-[cell-focused]:before:absolute data-[cell-focused]:before:top-[var(--data-grid-overlay-top,-1px)] data-[cell-focused]:before:start-[var(--data-grid-overlay-start,-1px)] data-[cell-focused]:before:end-[var(--data-grid-overlay-end,-1px)] data-[cell-focused]:before:bottom-[var(--data-grid-overlay-bottom,-1px)] data-[cell-focused]:before:border-primary data-[cell-focused]:before:content-[''] data-[cell-selected]:before:border-e data-[cell-selected]:before:border-b data-[cell-selected]:not-data-[cell-edge-right]:before:border-e-border data-[cell-selected]:not-data-[cell-edge-bottom]:before:border-b-border data-[cell-focused]:not-data-[cell-selected]:before:border data-[cell-edge-top]:before:border-t data-[cell-edge-right]:before:border-e data-[cell-edge-bottom]:before:border-b data-[cell-edge-left]:before:border-s in-data-[cell-filling]:data-[cell-selected]:before:hidden in-data-[cell-filling]:data-[cell-focused]:before:hidden in-data-[cell-editing]:data-[cell-focused]:before:hidden in-[tr:last-child]:[--data-grid-overlay-bottom:0px] in-[tr:first-child]:[--data-grid-overlay-top:0px] first:[--data-grid-overlay-start:0px] last:[--data-grid-overlay-end:0px] [&:has(+td[data-pinned])]:[--data-grid-overlay-end:0px] [&:has(+[data-slot=data-grid-table-fill-body-cell]:last-child)]:[--data-grid-overlay-end:0px] [&:has(+[data-slot=data-grid-table-fill-body-cell]+td[data-pinned])]:[--data-grid-overlay-end:0px] [td[data-pinned]+&]:[--data-grid-overlay-start:0px] data-[cell-fill-target]:bg-primary/4 data-[cell-fill-target]:data-pinned:bg-[color-mix(in_oklab,var(--primary)_4%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))]";

/// Aspect d'une colonne, commun à toutes ses cellules : il n'est calculé qu'une fois par colonne.
#[derive(Clone, PartialEq)]
pub(super) struct Look {
    pub style: Option<String>,
    pub class: String,
    pub pinned: Option<&'static str>,
    /// Côté où un trait sépare la colonne épinglée des autres.
    pub last: Option<&'static str>,
}

#[derive(Clone, PartialEq)]
pub(super) struct Looks(Arc<BTreeMap<String, Look>>);

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Head,
    Body,
    Skeleton,
    /// Cellule vide qui prolonge une colonne épinglée.
    Blank,
}

/// Position d'une colonne épinglée, et largeur de la cellule.
fn cell_style(spot: &Spot, layout: DataGridLayout, part: Part) -> Option<String> {
    let head = part == Part::Head;
    let fixed = || format!("width:{}px", num(spot.width));
    let mut style = Vec::new();
    let width = if layout.columns_resizable {
        let name = if head { "header" } else { "col" };
        Some(format!("width:calc(var(--{name}-{}-size) * 1px)", spot.column.id()))
    } else {
        (head && layout.width == DataGridWidth::Fixed).then(fixed)
    };
    if layout.columns_pinnable && spot.column.can_pin() {
        let width = width.unwrap_or_else(fixed);
        match spot.pinned {
            Some(side) => {
                style.push(match side {
                    PinSide::Start => format!("inset-inline-start:{}px", num(spot.before)),
                    PinSide::End => format!("inset-inline-end:{}px", num(spot.after)),
                });
                // `contain` couperait le contour de la sélection.
                let clip = if layout.cell_selection && part == Part::Body { "" } else { ";contain:paint" };
                style.push(format!("position:sticky;transform:translateZ(0){clip}"));
                style.push(width);
                style.push("z-index:30;background-clip:padding-box".to_string());
            }
            None => style.push(width),
        }
    } else {
        style.extend(width);
    }
    if head && layout.header_sticky && spot.pinned.is_some() {
        style.push("top:0".to_string());
    }
    (!style.is_empty()).then(|| style.join(";"))
}

fn head_class(spot: &Spot, layout: DataGridLayout, floats: bool, edge: &str) -> String {
    let resizable = layout.columns_resizable && spot.column.can_resize();
    classes(&[
        (
            true,
            "text-foreground relative h-10 text-left align-middle font-medium rtl:text-right [&:has([role=checkbox])]:pe-0",
        ),
        (true, if layout.dense { "px-2 h-8" } else { "px-3" }),
        (layout.header_background, "bg-muted"),
        (layout.cell_border, "border-e"),
        (floats, "border-e-0"),
        (resizable, if spot.pinned.is_some() { "overflow-hidden" } else { "overflow-visible" }),
        (resizable && spot.last && spot.pinned != Some(PinSide::End), "pe-8"),
        (
            layout.columns_pinnable && spot.column.can_pin(),
            "data-pinned:bg-muted data-outer-pinned-col:bg-clip-padding data-pinned:isolate [&[data-pinned=end][data-last-col=end]]:shadow-[inset_calc(1px*var(--data-grid-dir,1))_0_0_0_var(--border)] [&[data-pinned=start][data-last-col=start]]:shadow-[inset_calc(-1px*var(--data-grid-dir,1))_0_0_0_var(--border)]",
        ),
        (true, &spot.column.definition.header_class),
        (spot.first || spot.last, edge),
    ])
}

fn body_class(spot: &Spot, layout: DataGridLayout, floats: bool, edge: &str, part: Part, marks: bool) -> String {
    let sheet = layout.cell_selection && part == Part::Body;
    classes(&[
        (true, "align-middle"),
        (true, if layout.dense { "px-2 py-1.5" } else { "px-3 py-2" }),
        (
            marks,
            "data-[cell-status=invalid]:after:border-t-destructive data-[cell-status]:relative data-[cell-status]:after:absolute data-[cell-status]:after:end-0 data-[cell-status]:after:top-0 data-[cell-status]:after:size-0 data-[cell-status]:after:border-s-[5px] data-[cell-status]:after:border-t-[5px] data-[cell-status]:after:border-s-transparent data-[cell-status]:after:content-[''] data-[cell-status=dirty]:after:border-t-amber-500",
        ),
        (layout.cell_border, "border-e"),
        (floats, "border-e-0"),
        (layout.columns_resizable && spot.column.can_resize() && !sheet, "truncate"),
        (true, &spot.column.definition.cell_class),
        (
            layout.columns_pinnable && spot.column.can_pin(),
            "data-pinned:isolate data-pinned:bg-[color:var(--data-grid-surface,var(--data-grid-card-surface,var(--background)))] [&[data-pinned=start][data-last-col=start]]:shadow-[inset_calc(-1px*var(--data-grid-dir,1))_0_0_0_var(--border)] [&[data-pinned=end][data-last-col=end]]:shadow-[inset_calc(1px*var(--data-grid-dir,1))_0_0_0_var(--border)]",
        ),
        (spot.first || spot.last, edge),
        (sheet, SHEET_CELL),
    ])
}

fn blank_class(spot: &Spot, layout: DataGridLayout) -> String {
    classes(&[
        (true, "p-0"),
        (layout.cell_border, "border-e"),
        (
            layout.columns_pinnable && spot.column.can_pin(),
            "data-pinned:isolate data-pinned:bg-[color:var(--data-grid-surface,var(--data-grid-card-surface,var(--background)))] [&[data-pinned=end][data-last-col=end]]:shadow-[inset_calc(1px*var(--data-grid-dir,1))_0_0_0_var(--border)] [&[data-pinned=start][data-last-col=start]]:shadow-[inset_calc(-1px*var(--data-grid-dir,1))_0_0_0_var(--border)]",
        ),
    ])
}

impl DataGridContext {
    pub(super) fn looks(self, part: Part) -> Memo<Looks> {
        Memo::new(move |_| {
            let layout = self.layout();
            let edge = self.classes.with(|classes| classes.edge_cell.clone());
            let marks = part == Part::Body && self.custom(|custom| custom.cell_status.is_some());
            let has_end = self.table.has_end_pinned();
            let look = |spot: &Spot| {
                // La bordure de la dernière colonne libre flotterait contre la place libre qui la suit.
                let floats = layout.cell_border
                    && layout.columns_resizable
                    && (layout.columns_pinnable || !has_end)
                    && spot.pinned.is_none()
                    && spot.last_there;
                Look {
                    style: cell_style(spot, layout, part),
                    class: match part {
                        Part::Head => head_class(spot, layout, floats, &edge),
                        Part::Blank => blank_class(spot, layout),
                        _ => body_class(spot, layout, floats, &edge, part, marks),
                    },
                    pinned: spot.pinned.map(PinSide::as_str),
                    last: match spot.pinned {
                        Some(PinSide::Start) if spot.last_there => Some("start"),
                        Some(PinSide::End) if spot.first_there => Some("end"),
                        _ => None,
                    },
                }
            };
            let looks = |spots: &super::Plan| {
                spots.0.iter().map(|spot| (spot.column.id().to_string(), look(spot))).collect::<BTreeMap<_, _>>()
            };
            Looks(Arc::new(self.plan.with(looks)))
        })
    }

    /// Cellules d'une ligne : l'identifiant d'une colonne, ou `None` pour la place libre.
    pub(super) fn cells(self) -> Vec<Option<String>> {
        let filled = self.layout().columns_resizable;
        self.plan.with(|plan| {
            let mut cells: Vec<_> = plan.0.iter().map(|spot| Some(spot.column.id().to_string())).collect();
            if filled {
                let end = plan.0.iter().position(|spot| spot.pinned == Some(PinSide::End));
                cells.insert(end.unwrap_or(cells.len()), None);
            }
            cells
        })
    }

    /// Une colonne qui occupe la place libre laisse vide la bande prévue pour elle.
    pub(super) fn fill_width(self) -> &'static str {
        if fill_column(self).is_some() { "width:0" } else { "width:var(--data-grid-fill-size, 0px)" }
    }
}

pub(super) fn read(
    looks: Memo<Looks>,
    column: StoredValue<String>,
    part: fn(&Look) -> Option<&'static str>,
) -> Option<&'static str> {
    column.with_value(|column| looks.with(|looks| looks.0.get(column).and_then(part)))
}

pub(super) fn look_style(looks: Memo<Looks>, column: StoredValue<String>) -> Option<String> {
    column.with_value(|column| looks.with(|looks| looks.0.get(column)?.style.clone()))
}

pub(super) fn look_class(looks: Memo<Looks>, column: StoredValue<String>) -> Option<String> {
    column.with_value(|column| looks.with(|looks| Some(looks.0.get(column)?.class.clone())))
}
