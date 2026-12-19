//! Repères laissés dans les vues pendant un geste.

use super::chip::{Chip, color_var, ghost_class, moved, truthy};
use super::model::{CalendarView, DaySpan, EventCalendarSegment, Place};
use super::store::{Board, EventCalendarDrag};
use crate::cn;
use crate::date::{Date, TimeZone};
use crate::schedule::{MomentRange, ScheduleSlot};
use leptos::prelude::*;

/// Colonnes qu'occupe une barre, parmi celles qui sont affichées.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Columns {
    pub first: usize,
    pub count: usize,
}

impl Columns {
    /// Colonnes des jours qui passent le test. Vide si aucun n'est affiché.
    pub fn of(days: &[Date], covers: impl Fn(Date) -> bool) -> Option<Self> {
        let first = days.iter().position(|day| covers(*day))?;
        let last = days.iter().rposition(|day| covers(*day))?;
        Some(Self { first, count: last - first + 1 })
    }

    /// Place dans la grille CSS. `offset` compte les colonnes qui précèdent les jours.
    pub fn style(self, offset: usize, lane: usize) -> String {
        format!("grid-column:{} / span {};grid-row:{}", self.first + offset + 1, self.count, lane + 1)
    }
}

/// Jours que couvre une période, du premier au dernier compris.
pub(super) fn covered(range: MomentRange, zone: TimeZone) -> (Date, Date) {
    (zone.date(range.start), zone.date(range.end + -1))
}

/// Geste en cours, sur une rangée de jours.
#[derive(Clone, PartialEq)]
pub(super) struct DayGhost {
    pub drag: EventCalendarDrag,
    pub columns: Columns,
    is_start: bool,
    is_end: bool,
    day: Date,
}

impl DayGhost {
    /// `row` couvre la rangée entière, même quand certains de ses jours sont masqués.
    pub fn new(drag: &EventCalendarDrag, days: &[Date], row: DaySpan, zone: TimeZone) -> Option<Self> {
        let (start, last) = covered(drag.range(), zone);
        let columns = Columns::of(days, |day| day >= start && day <= last)?;
        Some(Self {
            drag: drag.clone(),
            columns,
            is_start: start >= row.start,
            is_end: last < row.end,
            day: days[columns.first],
        })
    }

    /// Repère à la place visée. Pour un bord tiré, il contient une copie de l'évènement ; pour un déplacement, la copie
    /// suit déjà le pointeur.
    pub fn view(self, board: Board, view: CalendarView, class: &'static str) -> impl IntoView {
        let Self { drag, is_start, is_end, day, .. } = self;
        let (is_move, valid) = (drag.is_move(), drag.valid);
        let preview = (!is_move).then(|| {
            let segment = EventCalendarSegment {
                occurrence: moved(&drag, drag.all_day),
                day,
                is_start,
                is_end,
                minutes: None,
                place: Place::default(),
            };
            let class = cn!("h-full inset-ring-0", if valid { "" } else { "opacity-60" });
            preview(board, view, segment, class)
        });
        view! {
            <div
                data-slot="event-calendar-drag-ghost"
                data-kind=kind(&drag)
                data-drop-invalid=(!valid).then_some("true")
                class=cn!(class, ghost_class(is_move, valid), board.class(|classes| classes.drag_ghost))
                style=color_var(drag.occurrence.event.color.as_deref())
            >
                {preview}
            </div>
        }
    }
}

/// Nom du geste, pour l'attribut `data-kind`.
pub(super) fn kind(drag: &EventCalendarDrag) -> &'static str {
    use crate::schedule::UpdateSource;
    match drag.source {
        UpdateSource::ResizeStart => "resize-start",
        UpdateSource::ResizeEnd => "resize-end",
        _ => "move",
    }
}

/// Copie inerte d'un évènement.
pub(super) fn preview(board: Board, view: CalendarView, segment: EventCalendarSegment, class: String) -> AnyView {
    let (segment, class) = (Signal::stored(segment), Signal::stored(class));
    Chip { board, view, segment, class, is_preview: true, keeps_focus: false }.view()
}

/// Créneau de journées entières en cours de tracé, vu d'un jour : y commence-t-il, y finit-il ?
pub(super) fn draft_on(board: Board, day: Date) -> Memo<Option<(ScheduleSlot, bool, bool)>> {
    let zone = board.rules.zone;
    Memo::new(move |_| {
        let draft = board.draft.get().filter(|draft| draft.all_day)?;
        let (start, last) = covered(MomentRange::new(draft.start, draft.end), zone.get());
        (day >= start && day <= last).then_some((draft, day == start, day == last))
    })
}

/// Accord de la place visée, si le geste en cours couvre ce jour.
pub(super) fn drop_on(board: Board, day: Date, by_day_only: bool) -> Memo<Option<&'static str>> {
    Memo::new(move |_| {
        let zone = board.rules.zone.get();
        board.drag.with(|drag| {
            let drag = drag.as_ref().filter(|drag| drag.by_day || !by_day_only)?;
            let (start, last) = covered(drag.range(), zone);
            (day >= start && day <= last).then_some(if drag.valid { "valid" } else { "invalid" })
        })
    })
}

/// Ce que les cases d'un même jour ont en commun dans toutes les vues.
#[derive(Clone, Copy)]
pub(super) struct DayLook {
    pub is_today: Memo<bool>,
    pub is_off: Signal<Option<String>>,
    /// Classes du jour non travaillé.
    pub off_class: Memo<&'static str>,
}

impl DayLook {
    pub fn new(board: Board, day: Date) -> Self {
        let off_class = Memo::new(move |_| board.off_class(day));
        Self {
            is_today: Memo::new(move |_| board.today.get() == day),
            is_off: truthy(move || off_class.get().is_some()),
            off_class: Memo::new(move |_| off_class.get().unwrap_or_default()),
        }
    }
}
