//! Tableau qui n'affiche que ses lignes visibles : d'après `data-grid-table-virtual.tsx` (MIT, ReUI).

use super::super::dnd::Dragging;
use super::super::looks::{Looks, Part, classes, look_class, look_style, read};
use super::super::sizing::scroll_viewport;
use super::super::{DataGridContext, DataGridWidth, use_data_grid};
use super::*;
use crate::components::misc::Spinner;
use crate::overlay::dom::{Frame, observe_size};
use crate::virtualize::{ScrollAlign, Window};
use leptos::attr::any_attribute::AnyAttribute;
use leptos::web_sys::HtmlElement;

/// Lignes affichées, dans l'ordre. Les hauteurs vides remplacent celles qui ne le sont pas.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Entry {
    Row(String),
    Before,
    After,
    Fetching,
    Complete,
}

#[derive(Clone, PartialEq)]
struct Sections {
    top: Vec<String>,
    center: Arc<Vec<String>>,
    bottom: Vec<String>,
}

impl Sections {
    fn read(grid: DataGridContext) -> Self {
        let ids = |rows: Vec<GridRow>| rows.iter().map(|row| row.id().to_string()).collect::<Vec<_>>();
        let table = grid.table;
        if !grid.layout().rows_pinnable {
            return Self { top: Vec::new(), center: Arc::new(ids(table.page_rows())), bottom: Vec::new() };
        }
        Self {
            top: ids(table.rows_at(RowEdge::Top)),
            center: Arc::new(ids(table.free_rows())),
            bottom: ids(table.rows_at(RowEdge::Bottom)),
        }
    }

    fn count(&self) -> usize {
        self.top.len() + self.center.len() + self.bottom.len()
    }
}

/// Ligne à montrer : le défilement ne repart que si l'un de ces éléments change.
#[derive(Clone, PartialEq)]
struct Reveal {
    index: usize,
    row: String,
    align: ScrollAlign,
    smooth: bool,
    sticky: bool,
    windowed: bool,
}

/// Tableau dont seules les lignes visibles sont dans la page. À placer dans un `DataGridScrollArea`, ou à utiliser
/// seul avec `height`.
///
/// Les lignes du tableau doivent toutes être fournies d'un coup : le créer avec `manual_pagination()`.
#[component]
pub fn DataGridTableVirtual(
    /// Hauteur du tableau quand il défile lui-même, par exemple `480px`.
    #[prop(into, optional)]
    height: MaybeProp<String>,
    /// Hauteur supposée d'une ligne, en pixels.
    #[prop(default = 48.0)]
    estimate_size: f64,
    /// Hauteur supposée de chaque ligne, quand elles diffèrent.
    #[prop(into, optional)]
    row_size: Option<Callback<(usize, GridRow), f64>>,
    /// Mesure les lignes affichées au lieu de se fier à leur hauteur supposée.
    #[prop(optional)]
    measure_rows: bool,
    /// Nombre de lignes gardées de chaque côté des lignes visibles.
    #[prop(default = 10)]
    overscan: usize,
    /// Faux pour afficher toutes les lignes.
    #[prop(into, default = true.into())]
    virtual_rows: Signal<bool>,
    /// N'affiche aussi que les colonnes visibles. Demande des largeurs fixes ; les colonnes épinglées restent.
    #[prop(into, optional)]
    virtual_columns: Signal<bool>,
    /// Nombre de colonnes gardées de chaque côté des colonnes visibles.
    #[prop(default = 3)]
    column_overscan: usize,
    /// Anime le défilement vers la ligne ou la colonne demandée.
    #[prop(into, optional)]
    smooth_scroll: Signal<bool>,
    /// Ligne à montrer, d'après son rang parmi les lignes non épinglées.
    #[prop(into, optional)]
    scroll_to_row: Signal<Option<usize>>,
    #[prop(into, optional)] scroll_to_row_align: Signal<ScrollAlign>,
    /// Colonne à montrer, d'après son rang parmi les colonnes non épinglées. Sans effet si `virtual_columns` est faux.
    #[prop(into, optional)]
    scroll_to_column: Signal<Option<usize>>,
    #[prop(into, optional)] scroll_to_column_align: Signal<ScrollAlign>,
    /// Lignes du pied, faites de `DataGridTableFootRow`.
    #[prop(into, optional)]
    footer_content: Option<ViewFn>,
    /// Faux si l'en-tête est placé à part avec `DataGridTableHeader`.
    #[prop(default = true)]
    render_header: bool,
    /// Appelé une fois par page quand la dernière ligne approche.
    #[prop(into, optional)]
    on_fetch_more: Option<Callback<()>>,
    /// Vrai pendant le chargement de la page suivante.
    #[prop(into, optional)]
    is_fetching_more: Signal<bool>,
    /// Faux quand tout est chargé.
    #[prop(into, default = true.into())]
    has_more: Signal<bool>,
    /// Nombre de lignes avant la dernière à partir duquel la suite est demandée.
    #[prop(optional)]
    fetch_more_offset: usize,
) -> impl IntoView {
    let grid = use_data_grid();
    let container = Slot::new();
    let sections = Memo::new(move |_| Sections::read(grid));
    let center = Memo::new(move |_| sections.with(|sections| sections.center.clone()));

    let rows_window = Window::new(false, move |measured| {
        let estimate = |(at, id): (usize, &String)| {
            measured.get(id).copied().unwrap_or_else(|| match row_size {
                Some(row_size) => grid.table.row(id).map_or(estimate_size, |row| row_size.run((at, row))),
                None => estimate_size,
            })
        };
        center.with(|ids| ids.iter().enumerate().map(estimate).collect())
    });
    let free_columns = Memo::new(move |_| {
        let free = |spot: &&super::super::Spot| spot.pinned.is_none();
        grid.plan.with(|plan| {
            plan.0.iter().filter(free).map(|spot| (spot.column.id().to_string(), spot.width)).collect::<Vec<_>>()
        })
    });
    let columns_window =
        Window::new(true, move |_| free_columns.with(|free| free.iter().map(|(_, width)| *width).collect()));
    // Sans largeur fixe, une cellule qui en remplace plusieurs changerait la largeur des autres.
    let windowed_columns = Memo::new(move |_| virtual_columns.get() && grid.layout().width != DataGridWidth::Auto);
    let columns = Memo::new(move |_| windowed_columns.get().then(|| columns_window.span(column_overscan)).flatten());
    let span = Memo::new(move |_| virtual_rows.get().then(|| rows_window.span(overscan)).flatten());

    let outside = RwSignal::new(false);
    Effect::new(move |_| {
        let node = container.get();
        let area = node.as_ref().and_then(scroll_viewport);
        outside.set(area.is_some());
        let scroller = area.or(node);
        rows_window.attach(scroller.clone());
        columns_window.attach(scroller);
    });

    // Colonne demandée.
    let column = Memo::new(move |_| {
        let at = scroll_to_column.get().filter(|_| windowed_columns.get())?;
        let id = free_columns.with(|free| free.get(at).map(|(id, _)| id.clone()))?;
        Some((at, id, scroll_to_column_align.get(), smooth_scroll.get()))
    });
    let ready = Memo::new(move |_| container.get().is_some());
    Effect::new(move |_| {
        if let Some((at, _, align, smooth)) = column.get().filter(|_| ready.get()) {
            columns_window.scroll_to(at, align, smooth);
        }
    });

    // Ligne demandée.
    let reveal = Memo::new(move |_| {
        let index = scroll_to_row.get()?;
        Some(Reveal {
            index,
            row: center.with(|ids| ids.get(index).cloned())?,
            align: scroll_to_row_align.get(),
            smooth: smooth_scroll.get(),
            sticky: render_header && grid.layout().header_sticky,
            windowed: virtual_rows.get(),
        })
    });
    let pending = StoredValue::new(None::<usize>);
    let show = move |reveal: &Reveal, smooth: bool, stop: bool| {
        let Some(node) = container.peek() else { return false };
        let scroller = scroll_viewport(&node).unwrap_or_else(|| node.clone());
        show_row(&node, &scroller, reveal, smooth, stop, rows_window)
    };
    Effect::new(move |last: Option<Option<Reveal>>| {
        let before = last.flatten();
        if !ready.get() {
            return before;
        }
        let wanted = reveal.get();
        pending.set_value(None);
        match &wanted {
            None if before.is_some() => {
                let scroller = container.peek().map(|node| scroll_viewport(&node).unwrap_or(node));
                if let Some(scroller) = scroller {
                    rows_window.scroll_to_offset(scroll_of(&scroller, "scrollTop"), false);
                }
            }
            Some(wanted) if !show(wanted, wanted.smooth, before.is_some()) && wanted.windowed => {
                pending.set_value(Some(wanted.index));
                rows_window.scroll_to(wanted.index, wanted.align, wanted.smooth);
            }
            _ => {}
        }
        wanted
    });
    // La ligne vient d'entrer dans la page : sa hauteur réelle et celle de l'en-tête fixent sa place exacte.
    let arrived = Frame::new();
    Effect::new(move |_| {
        let Some(span) = span.get() else { return };
        let Some(wanted) = reveal.get_untracked() else { return };
        if pending.get_value() == Some(wanted.index) && (span.first..=span.last).contains(&wanted.index) {
            arrived.request(move || {
                if show(&wanted, false, true) {
                    pending.set_value(None);
                }
            });
        }
    });

    // Page suivante, demandée une seule fois pour un même nombre de lignes.
    let asked_at = StoredValue::new(None::<usize>);
    if let Some(on_fetch_more) = on_fetch_more {
        Effect::new(move |_| {
            let count = center.with(|ids| ids.len());
            let Some(span) = span.get() else { return };
            if !has_more.get() || is_fetching_more.get() || asked_at.get_value() == Some(count) {
                return;
            }
            if span.last + 1 + fetch_more_offset >= count {
                asked_at.set_value(Some(count));
                on_fetch_more.run(());
            }
        });
    }

    let places =
        Memo::new(move |_| center.with(|ids| ids.iter().enumerate().map(|(at, id)| (id.clone(), at)).collect()));
    let infinite = on_fetch_more.is_some();
    let fetching = Memo::new(move |_| infinite && is_fetching_more.get());
    let complete = Memo::new(move |_| infinite && !has_more.get() && sections.with(|sections| sections.count() > 0));
    let seams = Memo::new(move |_| {
        sections.with(|Sections { top, center, bottom }| {
            let middle = !center.is_empty() || fetching.get() || complete.get();
            Seams {
                top: top.last().filter(|_| middle).cloned(),
                bottom: bottom.first().filter(|_| !top.is_empty() || middle).cloned(),
            }
        })
    });
    let lineup = Lineup::new(grid, Some(columns.into()));
    let rows = Rows {
        lineup,
        places: Some(places),
        window: measure_rows.then_some(rows_window),
        ..Rows::new(grid, seams, Dragging::default())
    };
    let entries = move || {
        keep_focus();
        sections.with(|Sections { top, center, bottom }| {
            let row = |id: &String| Entry::Row(id.clone());
            let mut entries: Vec<Entry> = top.iter().map(row).collect();
            if !virtual_rows.get() {
                entries.extend(center.iter().map(row));
            } else if let Some(span) = span.get().filter(|_| !center.is_empty()) {
                // Les lignes viennent parfois de diminuer, avant que la fenêtre ne soit recalculée.
                let last = span.last.min(center.len() - 1);
                entries.extend((span.before > 0.0).then_some(Entry::Before));
                entries.extend(center[span.first.min(last)..=last].iter().map(row));
                entries.extend((span.after > 0.0).then_some(Entry::After));
            }
            entries.extend(fetching.get().then_some(Entry::Fetching));
            entries.extend(complete.get().then_some(Entry::Complete));
            entries.extend(bottom.iter().map(row));
            entries
        })
    };
    let blank = grid.looks(Part::Blank);
    let gap = move |size: fn(Span) -> f64| {
        let style = move || span.get().map(|span| format!("height:{}px;padding:0", num(size(span))));
        utility_row(grid, blank, true, "p-0".to_string(), Signal::derive(style), ())
    };
    let status = move |class: &'static str, content: AnyView| {
        let class = cn!("text-muted-foreground py-4 text-center text-sm", class);
        utility_row(grid, blank, false, class, Signal::stored(None), content)
    };
    let entry = move |entry: Entry| match entry {
        Entry::Row(id) => body_row(rows, id).into_any(),
        Entry::Before => gap(|span| span.before).into_any(),
        Entry::After => gap(|span| span.after).into_any(),
        Entry::Fetching => status("", waiting(grid)).into_any(),
        Entry::Complete => status("py-3 text-xs", all_loaded(grid)).into_any(),
    };
    let empty = Memo::new(move |_| sections.with(|sections| sections.count() == 0));
    let body = move || match (empty.get(), empty.get() && grid.is_loading.get()) {
        // Un premier chargement n'est pas une liste vide.
        (true, true) => status("", waiting(grid)).into_any(),
        (true, false) => view! { <NoRows /> }.into_any(),
        _ => view! { <For each=entries key=Clone::clone children=entry /> }.into_any(),
    };
    let class = Signal::derive(move || if outside.get() { "" } else { "block" });
    let scrolls = Signal::derive(move || !outside.get());
    view! {
        <Viewport place=container class=class scrolls=scrolls height=Signal::derive(move || height.get())>
            <Base>
                {render_header.then(|| view! { <Head lineup=lineup /> })}
                {render_header.then(|| spacer(grid))}
                <tbody data-slot="data-grid-table-body" class=move || body_class(grid)>
                    {body}
                    {grid.custom(|custom| custom.append_row.as_ref().map(ViewFn::run))}
                    <AddRow />
                </tbody>
                {footer_content.map(|content| view! { <DataGridTableFoot>{content.run()}</DataGridTableFoot> })}
            </Base>
        </Viewport>
    }
}

/// Retient la hauteur d'une ligne affichée.
pub(super) fn measured(rows: Rows, window: Window, id: StoredValue<String>) -> AnyAttribute {
    let slot = Slot::new();
    Effect::new(move |_| {
        let Some(el) = slot.get() else { return };
        let measure = {
            let el = el.clone();
            move || {
                let place = untrack(|| id.try_with_value(|id| rows.place(id))).flatten();
                if let Some(at) = place.filter(|_| el.is_connected()) {
                    id.with_value(|id| window.measure(at, id, f64::from(el.offset_height())));
                }
            }
        };
        measure();
        observe_size(&el, measure);
    });
    slot.capture()
}

fn waiting(grid: DataGridContext) -> AnyView {
    let message = match grid.custom(|custom| custom.fetching_message.clone()) {
        Some(message) => message.run(),
        None => grid.loading_message(),
    };
    view! { <div class="flex items-center justify-center gap-2"><Spinner class="size-4 opacity-60" /> {message}</div> }
        .into_any()
}

fn all_loaded(grid: DataGridContext) -> AnyView {
    match grid.custom(|custom| custom.all_loaded_message.clone()) {
        Some(message) => message.run(),
        None => (move || grid.i18n.get().all_rows_loaded).into_any(),
    }
}

/// Ligne faite d'une seule cellule entre les colonnes épinglées.
fn utility_row(
    grid: DataGridContext,
    looks: Memo<Looks>,
    hidden: bool,
    class: String,
    style: Signal<Option<String>>,
    content: impl IntoView + 'static,
) -> impl IntoView {
    let count = move || grid.plan.with(|plan| plan.0.iter().filter(|spot| spot.pinned.is_none()).count().max(1));
    let pinned = move |side: PinSide| {
        let ids = move || {
            let on_side = |spot: &&super::super::Spot| spot.pinned == Some(side);
            let id = |spot: &super::super::Spot| spot.column.id().to_string();
            grid.plan.with(|plan| plan.0.iter().filter(on_side).map(id).collect::<Vec<_>>())
        };
        let cell = move |id: String| {
            let id = StoredValue::new(id);
            view! {
                <td
                    aria-hidden="true"
                    data-pinned=move || read(looks, id, |look| look.pinned)
                    data-last-col=move || read(looks, id, |look| look.last)
                    style=move || look_style(looks, id)
                    class=move || look_class(looks, id)
                />
            }
        };
        view! { <For each=ids key=Clone::clone children=cell /> }
    };
    let fill = Memo::new(move |_| grid.layout().columns_resizable.then(|| grid.table.has_end_pinned()));
    let filled = move |before: bool| {
        move || (fill.get() == Some(before)).then(|| fill_cell(grid, "data-grid-table-fill-body-cell"))
    };
    view! {
        <tr aria-hidden=hidden.then_some("true")>
            {pinned(PinSide::Start)} <td colspan=count class=classes(&[(true, &class)]) style=move || style.get()>
                {content}
            </td> {filled(true)} {pinned(PinSide::End)} {filled(false)}
        </tr>
    }
}

/// Part du haut de la zone que l'en-tête fixe recouvre.
fn header_cover(node: &HtmlElement, scroller: &HtmlElement) -> f64 {
    let header = node.query_selector(":scope > [data-slot=\"data-grid-table\"] > thead").ok().flatten();
    let Some(header) = header else { return 0.0 };
    let (area, header) = (scroller.get_bounding_client_rect(), header.get_bounding_client_rect());
    let cover = header.bottom() - area.top();
    let overlaps = header.top() <= area.top() + 0.5 && cover > 0.0;
    if overlaps { cover.min(f64::from(scroller.client_height())) } else { 0.0 }
}

/// Amène une ligne déjà affichée à sa place. Renvoie faux si elle n'est pas dans la page.
fn show_row(
    node: &HtmlElement,
    scroller: &HtmlElement,
    reveal: &Reveal,
    smooth: bool,
    stop: bool,
    window: Window,
) -> bool {
    let selector = format!(":scope > [data-slot=\"data-grid-table\"] > tbody > tr[data-index=\"{}\"]", reveal.index);
    let Some(row) = node.query_selector(&selector).ok().flatten() else { return false };
    let (area, row) = (scroller.get_bounding_client_rect(), row.get_bounding_client_rect());
    let now = scroll_of(scroller, "scrollTop");
    let cover = if reveal.sticky { header_cover(node, scroller) } else { 0.0 };
    let (top, bottom) = (now + row.top() - area.top(), now + row.bottom() - area.top());
    let height = f64::from(scroller.client_height());
    let target = match reveal.align {
        ScrollAlign::Auto if top < now + cover => Some(top - cover),
        ScrollAlign::Auto => (bottom > now + height).then_some(bottom - height),
        ScrollAlign::Start => Some(top - cover),
        ScrollAlign::End => Some(bottom - height),
        ScrollAlign::Center => Some(top - cover - (((height - cover).max(0.0) - row.height()) / 2.0).max(0.0)),
    };
    let reach = (f64::from(scroller.scroll_height()) - height).max(0.0);
    match target.map(|target| target.max(0.0).min(reach)).filter(|target| (target - now).abs() >= 0.5) {
        Some(target) => window.scroll_to_offset(target, smooth),
        None if stop => window.scroll_to_offset(now, false),
        None => {}
    }
    true
}
