//! Pastilles au bord de l'axe, pour les lignes dont les barres sont hors de vue.

use super::bar::color_or_primary;
use super::gesture::is_rtl;
use super::travel::scroll_start;
use super::view::Sheet;
use crate::As;
use crate::components::{Tooltip, TooltipContent, TooltipProvider, TooltipTrigger};
use crate::date::Moment;
use crate::icons::{Icon, lucide};
use crate::overlay::Side;
use crate::overlay::dom::{Frame, hold, listen, microtask, num, observe_size, query_all, set_style};
use leptos::prelude::*;
use leptos::web_sys::{Event, HtmlElement, ScrollBehavior, ScrollToOptions};

#[derive(Clone, Debug, PartialEq)]
struct Chip {
    id: String,
    at_start: bool,
    top: f64,
    color: Option<String>,
    label: String,
    start: Moment,
    /// Défilement qui ramène la barre dans la vue.
    target: f64,
}

/// Lignes dont les barres sont toutes hors de vue, et place de leur pastille.
fn measure(sheet: Sheet) -> Vec<Chip> {
    let parts = sheet.board.parts;
    let (Some(pane), Some(viewport)) = (parts.timeline_pane.peek(), parts.timeline_viewport()) else {
        return Vec::new();
    };
    let frame = pane.get_bounding_client_rect();
    let find = |el: &HtmlElement, selector: &str| query_all(el, selector).into_iter().next();
    let header = find(&viewport, "[data-slot=gantt-timeline-header]");
    let header = header.map_or(0.0, |header| header.get_bounding_client_rect().bottom() - frame.top());
    let width = f64::from(viewport.scroll_width());
    let start = scroll_start(&viewport);
    let shown = f64::from(viewport.client_width());
    // Le zoom partage ce bord : il s'écarte quand une pastille tombe à sa hauteur.
    let zoom = find(&pane, "[data-slot=gantt-zoom]");
    let band = zoom.as_ref().map(|zoom| {
        let rect = zoom.get_bounding_client_rect();
        (rect.top() - frame.top() - 8.0, rect.bottom() - frame.top() + 8.0)
    });
    let mut collides = false;
    let mut found = Vec::new();
    let bars = sheet.bars.get_untracked();
    for row in query_all(&viewport, "[data-gantt-row]") {
        let Some(id) = row.get_attribute("data-gantt-row-id") else { continue };
        let Some(extent) = bars.get(&id).and_then(|bars| bars.extent.clone()) else { continue };
        let rect = row.get_bounding_client_rect();
        let top = rect.top() - frame.top() + rect.height() / 2.0;
        if top < header + 10.0 || top > frame.height() - 16.0 {
            continue;
        }
        let (from, to) = (extent.from * width, extent.to * width);
        let (at_start, target) = if to <= start + 2.0 {
            (true, from - 24.0)
        } else if from >= start + shown - 2.0 {
            collides |= band.is_some_and(|(above, below)| top >= above && top <= below);
            (false, to - shown + 24.0)
        } else {
            continue;
        };
        found.push(Chip {
            id,
            at_start,
            top: (top + 0.5).floor(),
            color: extent.color,
            label: extent.label,
            start: Moment::from_millis(extent.start as i64),
            target,
        });
    }
    if let Some(zoom) = zoom {
        set_style(&zoom, "--gantt-zoom-shift", Some(if collides { "28px" } else { "0px" }));
    }
    found
}

pub(super) fn chips(sheet: Sheet) -> impl IntoView {
    let board = sheet.board;
    let parts = board.parts;
    let found = RwSignal::new(Vec::<Chip>::new());
    let frame = Frame::new();
    let schedule = move || {
        if !frame.is_pending() {
            frame.request(move || {
                let next = untrack(|| measure(sheet));
                if found.try_with_untracked(|known| *known != next) == Some(true) {
                    found.set(next);
                }
            });
        }
    };
    Effect::new(move |_| {
        // Tout ce qui déplace les barres ou change la taille des panneaux.
        sheet.bars.track();
        sheet.width.track();
        sheet.tree_width.track();
        board.range.track();
        microtask(schedule);
    });
    Effect::new(move |_| {
        let Some(pane) = parts.timeline_pane.get() else { return };
        // Le défilement ne remonte pas dans la page : on l'écoute avant qu'il n'atteigne la partie défilante, qui
        // change avec l'échelle.
        hold(listen::<Event>(&pane, "scroll", true, move |_| schedule()));
        observe_size(&pane, schedule);
    });
    on_cleanup(move || {
        let zoom = parts.timeline_pane.peek().and_then(|pane| query_all(&pane, "[data-slot=gantt-zoom]").pop());
        if let Some(zoom) = zoom {
            set_style(&zoom, "--gantt-zoom-shift", None);
        }
    });

    let show = move |chip: Chip| {
        let Some(viewport) = parts.timeline_viewport() else { return };
        let target = chip.target.max(0.0);
        let options = ScrollToOptions::new();
        options.set_left(if is_rtl(&viewport) { -target } else { target });
        options.set_behavior(ScrollBehavior::Smooth);
        viewport.scroll_to_with_scroll_to_options(&options);
        // Le clavier suit jusqu'à la barre annoncée : la pastille va disparaître.
        let rows = query_all(&viewport, "[data-gantt-row-id]");
        let row = rows.into_iter().find(|row| row.get_attribute("data-gantt-row-id").as_ref() == Some(&chip.id));
        if let Some(bar) = row.and_then(|row| query_all(&row, "[data-slot=gantt-bar]").into_iter().next()) {
            crate::overlay::dom::focus(&bar, true);
        }
    };
    let chip = move |first: Chip| {
        let at_start = first.at_start;
        let chip = Memo::new(move |before: Option<&Chip>| {
            let same = |known: &&Chip| known.id == first.id && known.at_start == at_start;
            let own = found.with(|found| found.iter().find(same).cloned());
            own.or_else(|| before.cloned()).unwrap_or_else(|| first.clone())
        });
        let label = move || chip.with(|chip| chip.label.clone());
        let color = move || format!("background:{}", chip.with(|chip| color_or_primary(chip.color.as_deref())));
        let side = if at_start { "inset-inline-start:0.5rem" } else { "inset-inline-end:0.875rem" };
        let render = As::button()
            .slot("gantt-offscreen-chip")
            .attr("type", "button")
            .attr("data-side", if at_start { "start" } else { "end" })
            .attr("aria-label", Signal::derive(move || (board.rules.labels.get().jump_to_bar)(&label())))
            .attr("style", Signal::derive(move || format!("top:{}px;{side}", num(chip.with(|chip| chip.top)))))
            .with_class("bg-background text-muted-foreground hover:text-foreground pointer-events-auto absolute flex size-5 -translate-y-1/2 cursor-pointer items-center justify-center rounded-full border shadow-xs")
            .on_click(move || show(chip.get_untracked()));
        let icon = if at_start { lucide::CHEVRON_LEFT_ICON } else { lucide::CHEVRON_RIGHT_ICON };
        let day = move || {
            let start = board.rules.zone.get().wall(chip.with(|chip| chip.start));
            start.format_in("MMM d, yyyy", board.rules.locale.get())
        };
        view! {
            <Tooltip>
                <TooltipTrigger render=render>
                    <Icon icon=icon class="size-3" />
                    <span
                        aria-hidden="true"
                        class="ring-background absolute -end-px -top-px size-1.5 rounded-full ring-1"
                        style=color
                    ></span>
                </TooltipTrigger>
                <TooltipContent side=if at_start { Side::Right } else { Side::Left }>
                    <div class="font-medium">{label}</div>
                    <div class="opacity-80">{day}</div>
                </TooltipContent>
            </Tooltip>
        }
    };
    let is_empty = Memo::new(move |_| found.with(Vec::is_empty));
    move || {
        (!is_empty.get()).then(|| {
            view! {
                <div
                    data-slot="gantt-offscreen-chips"
                    class="pointer-events-none absolute inset-0 z-30 overflow-hidden"
                >
                    <TooltipProvider delay=600.0 close_delay=0.0 timeout=300.0>
                        <For
                            each=move || found.get()
                            key=|chip| (chip.id.clone(), chip.at_start)
                            children=chip
                        />
                    </TooltipProvider>
                </div>
            }
        })
    }
}
