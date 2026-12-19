//! Presse-papiers : texte séparé par des tabulations, collage et effacement des cellules.

use super::{
    DataGridCellChange, DataGridCellRefusal, DataGridCellRejection, DataGridCellsChange, DataGridCellsCopy,
    DataGridCellsSource, Shown, active_bounds, columns_in, focus_target, rows_in,
};
use crate::components::data_grid::DataGridContext;
use crate::overlay::dom::{Listener, body, focus, listen, prop, target_of};
use crate::table::{CellBounds, CellRange, DataTable, GridCell, GridRow};
use js_sys::{Array, Function, Object, Promise, Reflect};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{ClipboardEvent, Element, HtmlElement};

// ------------------------------------------------------------------ texte

/// Texte d'un bloc de cellules, tel que l'écrivent Excel et Google Sheets.
pub fn data_grid_clipboard_text(cells: &[Vec<String>]) -> String {
    let field = |field: &String| match field.contains(['\t', '\n', '\r', '"']) {
        true => format!("\"{}\"", field.replace('"', "\"\"")),
        false => field.clone(),
    };
    let line = |line: &Vec<String>| line.iter().map(field).collect::<Vec<_>>().join("\t");
    cells.iter().map(line).collect::<Vec<_>>().join("\r\n")
}

/// Cellules d'un texte copié dans un tableur. Une cellule entre guillemets peut contenir des tabulations et des lignes.
pub fn parse_data_grid_clipboard_text(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            '"' if quoted => {
                if letters.next_if_eq(&'"').is_some() {
                    field.push('"');
                } else {
                    quoted = false;
                }
            }
            _ if quoted => field.push(letter),
            '"' if field.is_empty() => quoted = true,
            '\t' => row.push(std::mem::take(&mut field)),
            '\r' | '\n' => {
                if letter == '\r' {
                    letters.next_if_eq(&'\n');
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(letter),
        }
    }
    row.push(field);
    rows.push(row);
    // Excel termine son texte par un retour à la ligne, qui n'est pas une ligne de plus.
    if rows.len() > 1 && rows.last().is_some_and(|last| *last == [""]) {
        rows.pop();
    }
    rows
}

/// Version HTML, qui garde les retours à la ligne dans un tableur.
fn html(cells: &[Vec<String>]) -> String {
    let field = |field: &String| {
        let text = field.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        format!("<td>{}</td>", text.replace("\r\n", "<br>").replace(['\r', '\n'], "<br>"))
    };
    let line = |line: &Vec<String>| format!("<tr>{}</tr>", line.iter().map(field).collect::<String>());
    format!("<table><tbody>{}</tbody></table>", cells.iter().map(line).collect::<String>())
}

// ------------------------------------------------------------------ copie et effacement

/// Textes de la dernière plage.
pub(super) fn copied(table: DataTable, viewport: Option<&HtmlElement>, cut: bool) -> Option<DataGridCellsCopy> {
    let bound = active_bounds(table)?;
    let shown = Shown::read(table, viewport);
    let cells: Vec<Vec<String>> = table.places().with(|places| {
        let line = |row: &GridRow| columns_in(places, &bound).map(|column| column.cell_text(row)).collect();
        rows_in(places, &bound, &shown).map(line).collect()
    });
    (!cells.is_empty()).then(|| DataGridCellsCopy { text: data_grid_clipboard_text(&cells), cells, cut })
}

/// Effacement des cellules modifiables. Les autres sont ignorées sans être signalées.
pub(super) fn cleared(
    table: DataTable,
    viewport: Option<&HtmlElement>,
    source: DataGridCellsSource,
    active_only: bool,
) -> Option<DataGridCellsChange> {
    let bounds = if active_only { active_bounds(table).into_iter().collect() } else { table.cell_bounds() };
    let shown = Shown::read(table, viewport);
    let mut changes = Vec::new();
    table.places().with(|places| {
        for bound in &bounds {
            for row in rows_in(places, bound, &shown) {
                for column in columns_in(places, bound) {
                    if let Some(edit) = column.writable(row) {
                        changes.push(DataGridCellChange {
                            row: row.clone(),
                            column: column.id().to_string(),
                            previous: column.value(row),
                            value: edit.cleared.clone(),
                        });
                    }
                }
            }
        }
    });
    (!changes.is_empty()).then_some(DataGridCellsChange { source, changes, rejected: Vec::new() })
}

// ------------------------------------------------------------------ collage

/// Place un bloc collé, comme Excel : une seule cellule remplit la sélection, un bloc s'y répète s'il y entre un nombre
/// entier de fois, et sinon il se pose une fois depuis le coin, sans dépasser le tableau.
pub(super) fn pasted(
    table: DataTable,
    block: &[Vec<String>],
    viewport: Option<&HtmlElement>,
) -> Option<(DataGridCellsChange, CellBounds)> {
    let bound = active_bounds(table).filter(|_| !block.is_empty())?;
    let shown = Shown::read(table, viewport);
    table.places().with(|places| {
        // La copie passe les colonnes qui ne se sélectionnent pas : le collage aussi.
        let columns: Vec<_> = places
            .columns
            .iter()
            .enumerate()
            .skip(bound.left)
            .filter(|(_, column)| column.can_select_cells())
            .collect();
        let wide = columns.iter().filter(|(at, _)| *at <= bound.right).count();
        let tall = bound.bottom - bound.top + 1;
        if wide == 0 {
            return None;
        }
        let block_wide = block.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let repeats = tall % block.len() == 0 && wide % block_wide == 0;
        let (tall, wide) = if repeats { (tall, wide) } else { (block.len(), block_wide) };
        let rows: Vec<_> =
            places.rows.iter().enumerate().skip(bound.top).filter(|(_, row)| shown.has(row)).take(tall).collect();
        let (mut changes, mut rejected) = (Vec::new(), Vec::new());
        for (line, (_, row)) in rows.iter().enumerate() {
            let source = &block[line % block.len()];
            for (at, (_, column)) in columns.iter().take(wide).enumerate() {
                let raw = source.get(at % source.len().max(1)).map_or("", String::as_str);
                let value = match column.writable(row) {
                    Some(edit) => edit.parse(raw, row).ok_or(DataGridCellRefusal::Invalid),
                    None => Err(DataGridCellRefusal::ReadOnly),
                };
                match value {
                    Ok(value) => changes.push(DataGridCellChange {
                        row: (*row).clone(),
                        column: column.id().to_string(),
                        previous: column.value(row),
                        value,
                    }),
                    Err(reason) => rejected.push(DataGridCellRejection {
                        cell: GridCell::new(row.id(), column.id()),
                        raw: raw.to_string(),
                        reason,
                    }),
                }
            }
        }
        if changes.is_empty() && rejected.is_empty() {
            return None;
        }
        let target = CellBounds {
            top: bound.top,
            bottom: rows.last().map_or(bound.top, |(at, _)| *at),
            left: columns[0].0,
            right: columns[wide.min(columns.len()) - 1].0,
        };
        Some((DataGridCellsChange { source: DataGridCellsSource::Paste, changes, rejected }, target))
    })
}

pub(super) fn select_region(table: DataTable, region: CellBounds) {
    let range = table.places().with_untracked(|places| {
        let first = GridCell::new(places.rows.get(region.top)?.id(), places.columns.get(region.left)?.id());
        let bottom = region.bottom.min(places.rows.len().checked_sub(1)?);
        let last = GridCell::new(places.rows.get(bottom)?.id(), places.columns.get(region.right)?.id());
        Some(CellRange::new(first, last))
    });
    if let Some(range) = range {
        table.select_cells(range);
    }
}

// ------------------------------------------------------------------ évènements

/// Champ dont le texte a son propre presse-papiers. `data-cell-interactive` désigne un contrôle maison.
pub(super) fn is_field(target: Option<&Element>) -> bool {
    const FIELDS: &str = "input, textarea, select, [contenteditable], [data-cell-interactive]";
    target.is_some_and(|target| target.closest(FIELDS).ok().flatten().is_some())
}

pub(super) fn listen_to(grid: DataGridContext, viewport: &HtmlElement) -> Vec<Listener> {
    let events = grid.sheet.events;
    let copy = |cut: bool| {
        let frame = viewport.clone();
        move |ev: ClipboardEvent| {
            let data = ev.clipboard_data().filter(|_| !is_field(target_of(&ev).as_ref()));
            let Some(data) = data else { return };
            let Some(copy) = untrack(|| copied(grid.table, Some(&frame), cut)) else { return };
            ev.prevent_default();
            let _ = data.set_data("text/plain", &copy.text);
            let _ = data.set_data("text/html", &html(&copy.cells));
            announce(grid, &frame, copy);
        }
    };
    let frame = viewport.clone();
    let paste = move |ev: ClipboardEvent| {
        let data = ev.clipboard_data().filter(|_| events.change.is_some() && !is_field(target_of(&ev).as_ref()));
        let text = data.and_then(|data| data.get_data("text/plain").ok()).filter(|text| !text.is_empty());
        let Some(text) = text else { return };
        ev.prevent_default();
        let block = parse_data_grid_clipboard_text(&text);
        let Some((change, target)) = untrack(|| pasted(grid.table, &block, Some(&frame))) else { return };
        events.change(Some(change));
        if grid.selects_ranges() {
            select_region(grid.table, target);
        }
    };
    vec![
        listen(viewport, "copy", true, copy(false)),
        listen(viewport, "cut", true, copy(true)),
        listen(viewport, "paste", true, paste),
    ]
}

/// Prévient l'appelant d'une copie, puis efface les cellules coupées.
fn announce(grid: DataGridContext, viewport: &HtmlElement, copy: DataGridCellsCopy) {
    let events = grid.sheet.events;
    let cut = copy.cut;
    if let Some(on_copy) = events.copy {
        on_copy.run(copy);
    }
    if cut && events.change.is_some() {
        events.change(untrack(|| cleared(grid.table, Some(viewport), DataGridCellsSource::Cut, true)));
    }
}

/// Copie demandée au clavier. Un tableau n'est pas un champ : le navigateur ne lance pas lui-même la copie.
pub(super) fn copy_with_keys(grid: DataGridContext, viewport: &HtmlElement, cut: bool) {
    let Some(copy) = untrack(|| copied(grid.table, Some(viewport), cut)) else { return };
    let viewport = viewport.clone();
    leptos::task::spawn_local(async move {
        let written = write(&copy).await || write_with_selection(&copy.text, &viewport);
        if written && viewport.is_connected() {
            announce(grid, &viewport, copy);
        }
    });
}

async fn settled(promise: Result<JsValue, JsValue>) -> bool {
    let Ok(promise) = promise.and_then(|promise| promise.dyn_into::<Promise>()) else { return false };
    wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()
}

async fn write(copy: &DataGridCellsCopy) -> bool {
    let clipboard = prop(&window().navigator(), "clipboard");
    let item = prop(&window(), "ClipboardItem").dyn_into::<Function>();
    if let (Ok(item), Ok(write)) = (item, prop(&clipboard, "write").dyn_into::<Function>()) {
        let flavors = Object::new();
        for (kind, text) in [("text/plain", copy.text.clone()), ("text/html", html(&copy.cells))] {
            let options = web_sys::BlobPropertyBag::new();
            options.set_type(kind);
            if let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&Array::of1(&text.into()), &options) {
                let _ = Reflect::set(&flavors, &kind.into(), &blob);
            }
        }
        let item = Reflect::construct(&item, &Array::of1(&flavors));
        return settled(item.and_then(|item| write.call1(&clipboard, &Array::of1(&item)))).await;
    }
    match prop(&clipboard, "writeText").dyn_into::<Function>() {
        Ok(write) => settled(write.call1(&clipboard, &copy.text.as_str().into())).await,
        Err(_) => false,
    }
}

/// Dernier recours, sans connexion sécurisée : le texte passe par un champ caché.
fn write_with_selection(text: &str, viewport: &HtmlElement) -> bool {
    let page = document();
    let Ok(field) = page.create_element("textarea") else { return false };
    let field: HtmlElement = field.unchecked_into();
    let _ = Reflect::set(&field, &"value".into(), &text.into());
    let _ = field.set_attribute("style", "position: fixed; opacity: 0;");
    let _ = body().append_child(&field);
    if let Ok(select) = prop(&field, "select").dyn_into::<Function>() {
        let _ = select.call0(&field);
    }
    let copied = prop(&page, "execCommand")
        .dyn_into::<Function>()
        .and_then(|run| run.call1(&page, &"copy".into()))
        .is_ok_and(|done| done.is_truthy());
    field.remove();
    focus(&focus_target(viewport), false);
    copied
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter().map(|row| row.iter().map(ToString::to_string).collect()).collect()
    }

    #[test]
    fn text_survives_a_round_trip() {
        let block = cells(&[&["a", "b\tc"], &["say \"hi\"", "two\nlines"], &["", "x"]]);
        assert_eq!(parse_data_grid_clipboard_text(&data_grid_clipboard_text(&block)), block);
        assert_eq!(data_grid_clipboard_text(&cells(&[&["a", "b\"c"]])), "a\t\"b\"\"c\"");
    }

    #[test]
    fn the_last_newline_is_not_a_row() {
        assert_eq!(parse_data_grid_clipboard_text("1\t2\r\n3\t4\r\n"), cells(&[&["1", "2"], &["3", "4"]]));
        assert_eq!(parse_data_grid_clipboard_text("1\n\n"), cells(&[&["1"], &[""]]));
        assert_eq!(parse_data_grid_clipboard_text(""), cells(&[&[""]]));
    }
}
