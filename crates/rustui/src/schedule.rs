//! Évènements planifiés et leurs occurrences : la base commune du Gantt et de l'agenda (ReUI, MIT).

use crate::date::recurrence::{expand, is_visible};
use crate::date::{DateMatcher, Moment, RecurrenceRule, TimeZone};
use leptos::prelude::*;
use std::any::Any;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, LazyLock, Mutex};

// ------------------------------------------------------------------ évènements

/// Données propres à l'application, attachées à un évènement.
#[derive(Clone)]
pub struct ScheduleData(Arc<dyn Any + Send + Sync>);

impl ScheduleData {
    pub fn new<T: Send + Sync + 'static>(data: T) -> Self {
        Self(Arc::new(data))
    }

    /// Les données, si elles sont bien de ce type.
    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

impl PartialEq for ScheduleData {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for ScheduleData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleData")
    }
}

/// Évènement planifié. Les champs facultatifs se complètent à partir de [`ScheduleEvent::new`] :
///
/// ```
/// # use rustui::{Moment, ScheduleEvent};
/// # let (start, end) = (Moment::from_millis(0), Moment::from_millis(3_600_000));
/// let event = ScheduleEvent { progress: Some(40.0), ..ScheduleEvent::new("qa", "QA pass", start, end) };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleEvent {
    pub id: String,
    pub title: String,
    pub start: Moment,
    /// Fin, exclue. La même que le début pour un jalon.
    pub end: Moment,
    pub all_day: bool,
    pub recurrence: Option<RecurrenceRule>,
    /// Série dont cet évènement remplace une occurrence.
    pub recurring_event_id: Option<String>,
    /// Début de l'occurrence remplacée.
    pub original_start: Option<Moment>,
    /// Couleur CSS, par exemple `var(--color-blue-500)`.
    pub color: Option<String>,
    /// Ni déplacé ni redimensionné.
    pub read_only: bool,
    pub draggable: bool,
    pub resizable: bool,
    /// Les évènements de plus haute priorité se placent en premier.
    pub priority: i32,
    /// Ordre de superposition imposé.
    pub z_index: Option<i32>,
    /// Ligne ou ressource à laquelle il appartient.
    pub resource_id: Option<String>,
    /// Avancement, de 0 à 100.
    pub progress: Option<f64>,
    /// Période prévue au départ, à comparer avec la réelle. Sans durée, c'est un jalon.
    pub baseline: Option<MomentRange>,
    /// Identifiants des évènements à terminer avant celui-ci.
    pub dependencies: Vec<String>,
    pub data: Option<ScheduleData>,
}

impl ScheduleEvent {
    pub fn new(id: impl Into<String>, title: impl Into<String>, start: Moment, end: Moment) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            start,
            end,
            all_day: false,
            recurrence: None,
            recurring_event_id: None,
            original_start: None,
            color: None,
            read_only: false,
            draggable: true,
            resizable: true,
            priority: 0,
            z_index: None,
            resource_id: None,
            progress: None,
            baseline: None,
            dependencies: Vec::new(),
            data: None,
        }
    }
}

/// Une apparition d'un évènement. Un évènement qui se répète en a plusieurs.
#[derive(Clone, Debug, PartialEq)]
pub struct Occurrence {
    /// Identifiant propre à l'occurrence : celui de l'évènement et son début.
    pub key: String,
    pub event: Arc<ScheduleEvent>,
    pub start: Moment,
    pub end: Moment,
    /// Rang dans la série. Vide si l'évènement ne se répète pas.
    pub index: Option<usize>,
}

impl Occurrence {
    fn new(event: &Arc<ScheduleEvent>, start: Moment, end: Moment, index: Option<usize>) -> Self {
        Self { key: format!("{}::{}", event.id, start.to_iso()), event: Arc::clone(event), start, end, index }
    }

    pub fn is_recurring(&self) -> bool {
        self.index.is_some()
    }

    pub const fn range(&self) -> MomentRange {
        MomentRange::new(self.start, self.end)
    }

    /// Vrai pour un jalon, qui n'a pas de durée.
    pub fn is_milestone(&self) -> bool {
        self.start == self.end
    }
}

/// Période entre deux instants. La fin est exclue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MomentRange {
    pub start: Moment,
    pub end: Moment,
}

impl MomentRange {
    pub const fn new(start: Moment, end: Moment) -> Self {
        Self { start, end }
    }

    pub fn contains(self, moment: Moment) -> bool {
        moment >= self.start && moment < self.end
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.start < other.end && self.end > other.start
    }

    /// Durée en millisecondes.
    pub fn length(self) -> i64 {
        self.end - self.start
    }
}

// ------------------------------------------------------------------ gestes

/// Gestes permis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScheduleInteractions {
    /// Déplacer un évènement.
    pub drag: bool,
    /// Changer son début ou sa fin.
    pub resize: bool,
    /// Choisir un créneau libre.
    pub select_slot: bool,
}

impl Default for ScheduleInteractions {
    fn default() -> Self {
        Self { drag: true, resize: true, select_slot: true }
    }
}

impl ScheduleInteractions {
    /// Aucun geste : lecture seule.
    pub const NONE: Self = Self { drag: false, resize: false, select_slot: false };
}

/// Origine d'une modification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateSource {
    Drag,
    ResizeStart,
    ResizeEnd,
    Keyboard,
    Api,
}

/// Nouveaux horaires proposés pour un évènement, avant d'être appliqués.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposedUpdate {
    pub event: Arc<ScheduleEvent>,
    /// Occurrence visée. Vide pour une modification faite par le programme.
    pub occurrence: Option<Occurrence>,
    pub start: Moment,
    pub end: Moment,
    pub all_day: bool,
    pub resource_id: Option<String>,
    pub source: UpdateSource,
}

/// Réponse à une modification proposée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateDecision {
    Accept,
    /// L'évènement garde ses horaires.
    Reject,
    /// Accepte avec ces horaires à la place.
    Adjust {
        start: Moment,
        end: Moment,
        all_day: bool,
    },
}

/// Créneau libre, choisi ou en cours de tracé.
#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleSlot {
    pub start: Moment,
    pub end: Moment,
    pub all_day: bool,
    pub resource_id: Option<String>,
}

/// Ce qui est sélectionné.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScheduleSelection {
    /// Clés des [`Occurrence`] choisies.
    pub keys: Vec<String>,
    pub slot: Option<ScheduleSlot>,
}

// ------------------------------------------------------------------ jours non travaillés

/// Jours non travaillés, marqués sur le fond. `true` désigne les week-ends et `false` aucun jour.
#[derive(Clone)]
pub struct OffDays {
    pub days: Vec<DateMatcher>,
    /// Classes du marquage, à la place de celles par défaut.
    pub class: Option<&'static str>,
}

impl Default for OffDays {
    fn default() -> Self {
        true.into()
    }
}

impl From<bool> for OffDays {
    fn from(weekends: bool) -> Self {
        Self { days: if weekends { vec![DateMatcher::Weekdays(vec![0, 6])] } else { Vec::new() }, class: None }
    }
}

impl From<Vec<DateMatcher>> for OffDays {
    fn from(days: Vec<DateMatcher>) -> Self {
        Self { days, class: None }
    }
}

// ------------------------------------------------------------------ occurrences

/// Calcule soi-même les occurrences d'un évènement. `None` s'en remet au calcul habituel.
pub type OccurrencesOf = Callback<(Arc<ScheduleEvent>, MomentRange, TimeZone), Option<Vec<MomentRange>>>;

/// Ordre par défaut : le début, puis la durée, de la plus longue à la plus courte.
pub(crate) fn by_start(a: &Occurrence, b: &Occurrence) -> Ordering {
    a.start.cmp(&b.start).then_with(|| (b.end - b.start).cmp(&(a.end - a.start))).then_with(|| a.key.cmp(&b.key))
}

/// Signale une seule fois une répétition impossible à calculer.
fn report(event: &ScheduleEvent, error: &crate::date::RecurrenceError) {
    static KNOWN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);
    if KNOWN.lock().is_ok_and(|mut known| known.insert(event.id.clone())) {
        leptos::logging::warn!("{}: {error}", event.id);
    }
}

/// Occurrences qui touchent la période, dans l'ordre par défaut.
pub(crate) fn occurrences_in(
    events: &[Arc<ScheduleEvent>],
    range: MomentRange,
    zone: TimeZone,
    custom: Option<OccurrencesOf>,
) -> Vec<Occurrence> {
    // Une occurrence modifiée à part remplace celle de sa série.
    let mut replaced: HashMap<&str, HashSet<Moment>> = HashMap::new();
    for event in events {
        if let (Some(series), Some(start)) = (&event.recurring_event_id, event.original_start) {
            replaced.entry(series).or_default().insert(start);
        }
    }
    let shown = (range.start, range.end);
    let mut found = Vec::new();
    for event in events {
        let replaced = replaced.get(event.id.as_str());
        let kept = |start: Moment| replaced.is_none_or(|starts| !starts.contains(&start));
        if let Some(own) = custom.and_then(|custom| custom.run((Arc::clone(event), range, zone))) {
            let visible = |(_, own): &(usize, MomentRange)| kept(own.start) && is_visible(own.start, own.end, shown);
            let own = own.into_iter().enumerate().filter(visible);
            found.extend(own.map(|(index, own)| Occurrence::new(event, own.start, own.end, Some(index))));
            continue;
        }
        let Some(rule) = &event.recurrence else {
            if kept(event.start) && is_visible(event.start, event.end, shown) {
                found.push(Occurrence::new(event, event.start, event.end, None));
            }
            continue;
        };
        match expand(rule, (event.start, event.end), shown, zone) {
            Ok(repeats) => {
                let repeats = repeats.into_iter().filter(|repeat| kept(repeat.start));
                found.extend(repeats.map(|one| Occurrence::new(event, one.start, one.end, Some(one.index))));
            }
            Err(error) => report(event, &error),
        }
    }
    found.sort_by(by_start);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Frequency;

    #[test]
    fn occurrence_remplacee() {
        let at = |day: i64, hour: i64| Moment::from_millis((day * 24 + hour) * 3_600_000);
        let rule = RecurrenceRule { count: Some(4), ..RecurrenceRule::new(Frequency::Daily) };
        let daily =
            ScheduleEvent { recurrence: Some(rule), ..ScheduleEvent::new("jour", "Point", at(0, 9), at(0, 10)) };
        let moved = ScheduleEvent {
            recurring_event_id: Some("jour".into()),
            original_start: Some(at(1, 9)),
            ..ScheduleEvent::new("seul", "Point déplacé", at(1, 15), at(1, 16))
        };
        let late = ScheduleEvent::new("tard", "Hors période", at(9, 0), at(9, 1));
        let events: Vec<_> = [daily, moved, late].into_iter().map(Arc::new).collect();
        let found = occurrences_in(&events, MomentRange::new(at(0, 0), at(3, 0)), TimeZone::UTC, None);
        let starts: Vec<_> = found.iter().map(|one| (one.event.id.as_str(), one.start, one.index)).collect();
        assert_eq!(
            starts,
            [("jour", at(0, 9), Some(0)), ("seul", at(1, 15), None), ("jour", at(2, 9), Some(2))],
            "la deuxième occurrence laisse place à celle qui la remplace"
        );
        assert_eq!(found[0].key, "jour::1970-01-01T09:00:00.000Z");
    }
}
