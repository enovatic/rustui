//! Place des barres : pistes d'une ligne, hauteur des lignes, périodes prévues, synthèses et liens.

use super::labels::GanttLabels;
use super::model::{GanttResource, GanttScheduleMode, GanttSegment, GanttVariance, baseline_of};
use crate::date::Moment;
use crate::overlay::dom::num;
use crate::schedule::{MomentRange, Occurrence, ScheduleEvent};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Une barre occupe au moins cette durée au moment de choisir sa piste, pour que deux barres minuscules ne se
/// superposent pas.
const MIN_LENGTH: i64 = 30 * 60_000;

// ------------------------------------------------------------------ lignes

/// Ligne affichée, avec sa place dans l'arbre.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttRow {
    pub resource: Arc<GanttResource>,
    pub parent_id: Option<String>,
    /// Profondeur dans l'arbre, 0 à la racine.
    pub depth: usize,
    /// Contient d'autres lignes.
    pub is_group: bool,
    /// Ses enfants sont repliés.
    pub collapsed: bool,
}

/// Lignes visibles de l'arbre, de haut en bas.
pub(super) fn rows_of(resources: &[GanttResource], collapsed: &[String]) -> Vec<GanttRow> {
    fn walk(
        found: &mut Vec<GanttRow>,
        nodes: &[GanttResource],
        collapsed: &[String],
        parent: Option<&str>,
        depth: usize,
    ) {
        for node in nodes {
            let is_group = !node.children.is_empty();
            let closed = collapsed.contains(&node.id);
            found.push(GanttRow {
                resource: Arc::new(node.clone()),
                parent_id: parent.map(str::to_string),
                depth,
                is_group,
                collapsed: closed,
            });
            if is_group && !closed {
                walk(found, &node.children, collapsed, Some(&node.id), depth + 1);
            }
        }
    }
    let mut found = Vec::new();
    walk(&mut found, resources, collapsed, None, 0);
    found
}

// ------------------------------------------------------------------ pistes

/// Piste et horaires d'un évènement lors de la mise en page précédente.
#[derive(Clone, Copy)]
pub(super) struct Lane {
    lane: usize,
    start: Moment,
    end: Moment,
}

/// Évènement et rang dans sa série : contrairement à la clé d'occurrence, il ne change pas quand on la déplace.
type LaneKey = (String, usize);

pub(super) type Lanes = HashMap<LaneKey, Lane>;

fn lane_key(one: &Occurrence) -> LaneKey {
    (one.event.id.clone(), one.index.unwrap_or(0))
}

#[derive(Default)]
struct Tracks(Vec<Vec<(i64, i64)>>);

impl Tracks {
    fn is_free(&self, lane: usize, (from, to): (i64, i64)) -> bool {
        self.0.get(lane).is_none_or(|taken| !taken.iter().any(|&(start, end)| start < to && end > from))
    }

    fn first_free(&self, span: (i64, i64)) -> usize {
        (0..).find(|&lane| self.is_free(lane, span)).unwrap_or(0)
    }

    fn take(&mut self, lane: usize, span: (i64, i64)) {
        if self.0.len() <= lane {
            self.0.resize_with(lane + 1, Vec::new);
        }
        self.0[lane].push(span);
    }

    fn leave(&mut self, lane: usize, span: (i64, i64)) {
        if let Some(at) = self.0[lane].iter().position(|taken| *taken == span) {
            self.0[lane].swap_remove(at);
        }
    }
}

/// Répartit les barres d'une ligne en pistes. Une barre qui n'a pas bougé garde la sienne ; celle qu'on vient de
/// déplacer cherche la première libre. Renvoie le nombre de pistes.
fn pack(segments: &mut [GanttSegment], mode: GanttScheduleMode, before: &Lanes) -> usize {
    if segments.is_empty() || mode == GanttScheduleMode::Single {
        return 1;
    }
    let spans: Vec<_> = segments.iter().map(|one| (one.from, one.to.max(one.from + MIN_LENGTH))).collect();
    let mut order: Vec<usize> = (0..segments.len()).collect();
    order.sort_by(|&a, &b| {
        let key = |at: usize| (spans[at].0, spans[at].0 - spans[at].1);
        key(a).cmp(&key(b)).then_with(|| segments[a].occurrence.key.cmp(&segments[b].occurrence.key))
    });
    let mut tracks = Tracks::default();
    let mut lanes = vec![0; segments.len()];
    let mut pending = Vec::new();
    for &at in &order {
        let one = &segments[at].occurrence;
        let same = before.get(&lane_key(one)).filter(|known| (known.start, known.end) == (one.start, one.end));
        match same.filter(|known| tracks.is_free(known.lane, spans[at])) {
            Some(known) => {
                lanes[at] = known.lane;
                tracks.take(known.lane, spans[at]);
            }
            None => pending.push(at),
        }
    }
    for at in pending {
        lanes[at] = tracks.first_free(spans[at]);
        tracks.take(lanes[at], spans[at]);
    }
    // Une piste libérée au-dessus d'une barre la fait remonter.
    order.sort_by_key(|&at| (lanes[at], spans[at].0));
    for &at in &order {
        let lane = tracks.first_free(spans[at]);
        if lane < lanes[at] {
            tracks.leave(lanes[at], spans[at]);
            tracks.take(lane, spans[at]);
            lanes[at] = lane;
        }
    }
    let mut used = lanes.clone();
    used.sort_unstable();
    used.dedup();
    for (segment, lane) in segments.iter_mut().zip(lanes) {
        segment.lane = used.binary_search(&lane).unwrap_or(0);
    }
    used.len()
}

/// Première piste libre pendant cette période.
pub(super) fn free_lane(segments: &[GanttSegment], range: MomentRange) -> usize {
    let padded = |start: Moment, end: Moment| (start.millis(), end.millis().max(start.millis() + MIN_LENGTH));
    let (from, to) = padded(range.start, range.end);
    let busy: HashSet<usize> = segments
        .iter()
        .filter(|segment| {
            let (start, end) = padded(segment.occurrence.start, segment.occurrence.end);
            start < to && end > from
        })
        .map(|segment| segment.lane)
        .collect();
    (0..).find(|lane| !busy.contains(lane)).unwrap_or(0)
}

// ------------------------------------------------------------------ hauteur des lignes

/// Hauteurs, en rem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Heights {
    pub lane: f64,
    pub gap: f64,
    pub padding: f64,
    pub row: f64,
}

impl Heights {
    /// Haut d'une piste dans une ligne dont la première commence à `offset`.
    pub fn top(self, offset: f64, lane: usize) -> f64 {
        offset + lane as f64 * (self.lane + self.gap)
    }

    /// Hauteur de plusieurs pistes empilées.
    pub fn stack(self, lanes: usize) -> f64 {
        lanes as f64 * self.lane + (lanes as f64 - 1.0) * self.gap
    }
}

/// Période prévue, placée dans la ligne de son évènement.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Planned {
    pub event: Arc<ScheduleEvent>,
    pub plan: MomentRange,
    pub from: f64,
    pub to: f64,
    pub lane: usize,
    pub variance: GanttVariance,
}

/// Période prévue de la ligne elle-même.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RowPlan {
    pub plan: MomentRange,
    pub from: f64,
    pub to: f64,
    pub variance: Option<GanttVariance>,
}

/// Enveloppe des barres contenues dans une ligne repliable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Summary {
    pub from: f64,
    pub to: f64,
    pub progress: Option<f64>,
}

/// Étendue des barres d'une ligne, pour y revenir quand elles sont hors de vue.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Extent {
    pub from: f64,
    pub to: f64,
    pub color: Option<String>,
    pub label: String,
    pub start: f64,
}

/// Contenu d'une ligne. Les places sont des fractions de l'axe, les hauteurs sont en rem.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct RowBars {
    pub segments: Vec<GanttSegment>,
    pub lanes: usize,
    pub mode: GanttScheduleMode,
    pub plans: Vec<Planned>,
    pub plan: Option<RowPlan>,
    pub summary: Option<Summary>,
    pub extent: Option<Extent>,
    pub height: f64,
    /// Espace au-dessus de la première piste.
    pub offset: f64,
    /// Hauteur occupée par la première piste et ses marges : le titre de la ligne s'y centre.
    pub band: f64,
    /// Piste réservée au créneau en cours de tracé.
    pub draft: Option<usize>,
}

impl RowBars {
    /// Réserve une piste au créneau qu'on trace. La ligne s'agrandit vers le bas, sans rien déplacer.
    pub fn with_draft(&self, draft: MomentRange, heights: Heights) -> Self {
        let mut next = self.clone();
        if self.mode == GanttScheduleMode::Single {
            next.draft = Some(0);
            return next;
        }
        let lane = free_lane(&self.segments, draft);
        next.draft = Some(lane);
        next.height = self.height.max(self.offset * 2.0 + heights.stack(self.lanes.max(lane + 1)));
        next
    }
}

pub(super) struct LayoutSetup<'a> {
    pub rows: &'a [GanttRow],
    pub occurrences: &'a [Occurrence],
    pub events: &'a [Arc<ScheduleEvent>],
    pub range: MomentRange,
    pub heights: Heights,
    pub mode: GanttScheduleMode,
    pub summaries: bool,
    pub baselines: bool,
    pub labels: &'a GanttLabels,
    /// Avancement d'une ligne repliable, à partir des évènements qu'elle contient.
    pub progress: &'a dyn Fn(&GanttResource, &[Arc<ScheduleEvent>]) -> Option<f64>,
}

/// Avancement moyen, pondéré par la durée.
pub(super) fn mean_progress(events: &[Arc<ScheduleEvent>]) -> Option<f64> {
    let length = |event: &ScheduleEvent| (event.end - event.start).max(1) as f64;
    let total: f64 = events.iter().map(|event| length(event)).sum();
    let done: Vec<f64> =
        events.iter().filter_map(|event| event.progress.map(|progress| progress * length(event))).collect();
    (!done.is_empty()).then(|| (done.iter().sum::<f64>() / total + 0.5).floor().clamp(0.0, 100.0))
}

/// Une période prévue se voit-elle ? Un jalon posé sur la limite, oui.
fn is_plan_visible(plan: MomentRange, range: MomentRange) -> bool {
    if plan.start == plan.end { plan.start >= range.start && plan.start <= range.end } else { plan.overlaps(range) }
}

fn group<T>(items: impl Iterator<Item = (String, T)>) -> HashMap<String, Vec<T>> {
    let mut groups: HashMap<String, Vec<T>> = HashMap::new();
    for (key, item) in items {
        groups.entry(key).or_default().push(item);
    }
    groups
}

/// Place toutes les barres. `lanes` retient les pistes d'un appel à l'autre.
pub(super) fn lay_out(setup: &LayoutSetup, lanes: &mut Lanes) -> HashMap<String, Arc<RowBars>> {
    let LayoutSetup { range, heights, labels, .. } = *setup;
    let length = range.length();
    let place = |at: Moment| (at - range.start).clamp(0, length);
    let fraction = |at: i64| at as f64 / length as f64;
    let of_row = |one: &Occurrence| one.event.resource_id.clone().map(|id| (id, one.clone()));
    let occurrences = group(setup.occurrences.iter().filter_map(of_row));
    let events = group(setup.events.iter().filter_map(|one| one.resource_id.clone().map(|id| (id, Arc::clone(one)))));
    let mut next = Lanes::new();
    let mut found = HashMap::new();

    for row in setup.rows {
        let id = &row.resource.id;
        let own = occurrences.get(id).map_or(&[][..], Vec::as_slice);
        let mut segments: Vec<GanttSegment> = own
            .iter()
            .map(|one| GanttSegment {
                continues_before: one.start < range.start,
                continues_after: one.end > range.end,
                lane: 0,
                from: place(one.start),
                to: place(one.end),
                occurrence: one.clone(),
            })
            .collect();
        let mode = row.resource.schedule_mode.unwrap_or(setup.mode);
        let count = pack(&mut segments, mode, lanes);
        for segment in &segments {
            let Occurrence { start, end, .. } = segment.occurrence;
            next.insert(lane_key(&segment.occurrence), Lane { lane: segment.lane, start, end });
        }
        let own_events = events.get(id).map_or(&[][..], Vec::as_slice);
        let planned = |event: &Arc<ScheduleEvent>| {
            let plan = baseline_of(event).filter(|plan| is_plan_visible(*plan, range))?;
            // La dernière barre de l'évènement donne la piste. Si elle est hors de vue, la période prévue prend une
            // piste libre, ou ne s'affiche pas : sous une autre barre, elle semblerait lui appartenir.
            let bar = segments.iter().rev().find(|segment| segment.occurrence.event.id == event.id);
            let lane = match bar {
                Some(bar) => bar.lane,
                None if mode == GanttScheduleMode::Single || segments.is_empty() => 0,
                None => Some(free_lane(&segments, plan)).filter(|lane| *lane < count)?,
            };
            Some(Planned {
                event: Arc::clone(event),
                plan,
                from: fraction(place(plan.start)),
                to: fraction(place(plan.end)),
                lane,
                variance: GanttVariance::of(event.end, plan.end),
            })
        };
        let plans = if setup.baselines { own_events.iter().filter_map(planned).collect() } else { Vec::new() };

        let below = || row.resource.descendants().into_iter();
        let mut summary = None;
        if row.is_group && segments.is_empty() && setup.summaries {
            let inside = below().filter_map(|id| occurrences.get(id)).flatten();
            let (from, to) = inside
                .fold((i64::MAX, i64::MIN), |(from, to), one| (from.min(place(one.start)), to.max(place(one.end))));
            if to > from {
                let inside: Vec<_> = below().filter_map(|id| events.get(id)).flatten().cloned().collect();
                let progress = (setup.progress)(&row.resource, &inside);
                summary = Some(Summary { from: fraction(from), to: fraction(to), progress });
            }
        }
        let plan = row.resource.baseline.filter(|plan| setup.baselines && plan.end >= plan.start);
        let plan = plan.filter(|plan| is_plan_visible(*plan, range)).map(|plan| {
            let inside = below().filter_map(|id| events.get(id)).flatten();
            let latest = own_events.iter().chain(inside).map(|event| event.end).max();
            RowPlan {
                plan,
                from: fraction(place(plan.start)),
                to: fraction(place(plan.end)),
                variance: latest.map(|end| GanttVariance::of(end, plan.end)),
            }
        });

        let extent = match (segments.as_slice(), summary) {
            ([first, ..], _) => Some(Extent {
                from: fraction(segments.iter().map(|one| one.from).min().unwrap_or(0)),
                to: fraction(segments.iter().map(|one| one.to).max().unwrap_or(0)),
                color: first.occurrence.event.color.clone(),
                label: match segments.len() {
                    1 => first.occurrence.event.title.clone(),
                    count => (labels.events)(count),
                },
                start: segments.iter().map(|one| one.occurrence.start).min().unwrap_or(range.start).millis() as f64,
            }),
            ([], Some(Summary { from, to, .. })) => Some(Extent {
                from,
                to,
                color: None,
                label: row.resource.title.clone(),
                start: range.start.millis() as f64 + from * length as f64,
            }),
            ([], None) => None,
        };
        let stack = heights.stack(count);
        let height = heights.row.max(stack + 2.0 * heights.padding);
        let offset = (height - stack) / 2.0;
        let band = heights.lane + offset * 2.0;
        let bars =
            RowBars { segments, lanes: count, mode, plans, plan, summary, extent, height, offset, band, draft: None };
        found.insert(id.clone(), Arc::new(bars));
    }
    *lanes = next;
    found
}

// ------------------------------------------------------------------ liens entre évènements

/// Lien de la fin d'un évènement au début du suivant, en rem.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Link {
    pub from_id: String,
    pub to_id: String,
    pub from: (f64, f64),
    pub to: (f64, f64),
}

/// Liens visibles et hauteur totale des lignes. Un évènement hors de vue ou répété n'a pas de lien.
pub(super) fn links(
    rows: &[GanttRow],
    bars: &HashMap<String, Arc<RowBars>>,
    heights: Heights,
    length: i64,
    width: f64,
) -> (Vec<Link>, f64) {
    let x = |at: i64| at as f64 / length as f64 * width;
    let mut ends: HashMap<&str, (f64, f64)> = HashMap::new();
    let mut starts = Vec::new();
    let mut top = 0.0;
    for row in rows {
        let Some(bars) = bars.get(&row.resource.id) else { continue };
        for segment in bars.segments.iter().filter(|segment| !segment.occurrence.is_recurring()) {
            let y = top + heights.top(bars.offset, segment.lane) + heights.lane / 2.0;
            let event = &segment.occurrence.event;
            ends.insert(&event.id, (x(segment.to), y));
            starts.push((event, (x(segment.from), y)));
        }
        top += bars.height;
    }
    let one = |(event, to): (&Arc<ScheduleEvent>, (f64, f64))| -> Vec<Link> {
        let others = event.dependencies.iter().filter(|id| **id != event.id);
        let link = |id: &String| {
            let from = *ends.get(id.as_str())?;
            Some(Link { from_id: id.clone(), to_id: event.id.clone(), from, to })
        };
        others.filter_map(link).collect()
    };
    (starts.into_iter().flat_map(one).collect(), top)
}

/// Tracé du lien et de sa pointe.
pub(super) fn link_paths((x, y): (f64, f64), (to_x, to_y): (f64, f64), heights: Heights) -> (String, String) {
    const CLEARANCE: f64 = 0.625;
    const ARROW: f64 = 0.375;
    let end = to_x - ARROW;
    let half = ARROW * 0.6;
    let exit = num(x + CLEARANCE);
    let (end_text, to_y_text) = (num(end), num(to_y));
    let arrow =
        format!("M {} {to_y_text} L {end_text} {} L {end_text} {} Z", num(to_x), num(to_y - half), num(to_y + half));
    let start = format!("M {} {} H {exit}", num(x), num(y));
    if end >= x + CLEARANCE {
        return (format!("{start} V {to_y_text} H {end_text}"), arrow);
    }
    // Pas la place d'aller tout droit : le trait contourne par l'espace entre deux pistes.
    let step = heights.lane / 2.0 + heights.gap;
    let between = num(if to_y >= y { y + step } else { y - step });
    (format!("{start} V {between} H {} V {to_y_text} H {end_text}", num(to_x - CLEARANCE)), arrow)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHTS: Heights = Heights { lane: 1.25, gap: 0.1875, padding: 0.5, row: 2.5 };

    fn at(hour: i64) -> Moment {
        Moment::from_millis(hour * 3_600_000)
    }

    fn event(id: &str, from: i64, to: i64) -> ScheduleEvent {
        ScheduleEvent { resource_id: Some("r".into()), ..ScheduleEvent::new(id, id, at(from), at(to)) }
    }

    fn occurrences(events: &[ScheduleEvent]) -> Vec<Occurrence> {
        let events: Vec<_> = events.iter().cloned().map(Arc::new).collect();
        crate::schedule::occurrences_in(&events, MomentRange::new(at(0), at(100)), crate::date::TimeZone::UTC, None)
    }

    fn arrange(events: &[ScheduleEvent], resource: GanttResource, lanes: &mut Lanes) -> Arc<RowBars> {
        let labels = GanttLabels::default();
        let setup = LayoutSetup {
            rows: &rows_of(&[resource], &[]),
            occurrences: &occurrences(events),
            events: &events.iter().cloned().map(Arc::new).collect::<Vec<_>>(),
            range: MomentRange::new(at(0), at(100)),
            heights: HEIGHTS,
            mode: GanttScheduleMode::Multiple,
            summaries: true,
            baselines: true,
            labels: &labels,
            progress: &|_, events| mean_progress(events),
        };
        lay_out(&setup, lanes).remove("r").expect("la ligne existe")
    }

    fn lanes_of(bars: &RowBars) -> Vec<(&str, usize)> {
        let mut lanes: Vec<_> = bars.segments.iter().map(|one| (one.occurrence.event.id.as_str(), one.lane)).collect();
        lanes.sort_unstable();
        lanes
    }

    #[test]
    fn pistes_stables() {
        let row = || GanttResource::new("r", "Ligne");
        let mut memory = Lanes::new();
        let first = arrange(&[event("a", 0, 10), event("b", 5, 15), event("c", 20, 30)], row(), &mut memory);
        assert_eq!(lanes_of(&first), [("a", 0), ("b", 1), ("c", 0)]);
        assert_eq!((first.height, first.lanes, first.offset), (3.6875, 2, 0.5));
        let moved = arrange(&[event("a", 0, 10), event("b", 5, 15), event("c", 2, 30)], row(), &mut memory);
        assert_eq!(lanes_of(&moved), [("a", 0), ("b", 1), ("c", 2)], "seule la barre déplacée change de piste");
        let settled = arrange(&[event("b", 5, 15), event("c", 2, 30)], row(), &mut memory);
        assert_eq!(lanes_of(&settled), [("b", 0), ("c", 1)], "les pistes libérées se referment");
        assert_eq!(free_lane(&settled.segments, MomentRange::new(at(16), at(17))), 0);
        assert_eq!(free_lane(&settled.segments, MomentRange::new(at(14), at(17))), 2);
        assert_eq!(settled.with_draft(MomentRange::new(at(14), at(17)), HEIGHTS).height, 5.125);
        let single = GanttResource { schedule_mode: Some(GanttScheduleMode::Single), ..row() };
        assert_eq!(arrange(&[event("a", 0, 10), event("b", 5, 15)], single, &mut memory).lanes, 1);
    }

    #[test]
    fn prevu_et_synthese() {
        let late = ScheduleEvent { baseline: Some(MomentRange::new(at(0), at(8))), ..event("a", 5, 10) };
        let gone = ScheduleEvent { baseline: Some(MomentRange::new(at(6), at(7))), ..event("z", 200, 210) };
        let plan = Some(MomentRange::new(at(0), at(210)));
        let row = GanttResource { baseline: plan, ..GanttResource::new("r", "Ligne") };
        let bars = arrange(&[late, gone], row, &mut Lanes::new());
        assert_eq!(bars.plans.len(), 1, "sans piste libre, la période prévue ne s'affiche pas");
        assert_eq!((bars.plans[0].lane, bars.plans[0].variance, bars.plans[0].to), (0, GanttVariance::Late, 0.08));
        assert_eq!(bars.plan.and_then(|plan| plan.variance), Some(GanttVariance::OnTime));

        let rows = rows_of(&[GanttResource::group("g", "Groupe", [GanttResource::new("r", "Ligne")])], &["g".into()]);
        assert_eq!(rows.len(), 1);
        let half = ScheduleEvent { progress: Some(50.0), ..event("a", 10, 20) };
        let events: Vec<_> = [half, event("b", 20, 50)].into_iter().map(Arc::new).collect();
        assert_eq!(mean_progress(&events), Some(13.0));
        assert_eq!(mean_progress(&events[1..]), None);
    }

    #[test]
    fn traces() {
        let paths = |from, to| link_paths(from, to, HEIGHTS).0;
        assert_eq!(paths((10.0, 1.0), (20.0, 4.0)), "M 10 1 H 10.625 V 4 H 19.625");
        assert_eq!(paths((10.0, 1.0), (10.5, 4.0)), "M 10 1 H 10.625 V 1.8125 H 9.875 V 4 H 10.125");
        assert_eq!(link_paths((0.0, 1.0), (2.0, 1.0), HEIGHTS).1, "M 2 1 L 1.625 0.775 L 1.625 1.225 Z");
    }
}
