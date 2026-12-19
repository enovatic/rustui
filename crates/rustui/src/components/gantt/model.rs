//! Ce que montre un Gantt : échelles, lignes de l'arbre, barres et comparaison avec le prévu.

use crate::date::{Moment, TimeZone};
use crate::schedule::{MomentRange, Occurrence, ScheduleEvent};

/// Période affichée d'un coup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GanttScale {
    #[default]
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

impl GanttScale {
    /// Toutes les échelles, de la plus courte à la plus longue.
    pub const ALL: [Self; 5] = [Self::Day, Self::Week, Self::Month, Self::Quarter, Self::Year];

    pub(super) const fn as_str(self) -> &'static str {
        ["day", "week", "month", "quarter", "year"][self as usize]
    }

    /// Période de l'échelle autour de l'instant : celle qui est affichée, puis celle que nomme le titre. Elles ne
    /// diffèrent que pour le trimestre, affiché en semaines entières.
    pub(super) fn ranges(self, at: Moment, zone: TimeZone, week_start: u32) -> (MomentRange, MomentRange) {
        let day = zone.date(at);
        let span = |from, to| MomentRange::new(zone.midnight(from), zone.midnight(to));
        let exact = match self {
            Self::Day => span(day, day.add_days(1)),
            Self::Week => {
                let start = day.start_of_week(week_start);
                span(start, start.add_days(7))
            }
            Self::Month => span(day.start_of_month(), day.start_of_month().add_months(1)),
            Self::Quarter => {
                let start = day.start_of_month().add_months(-((day.month() as i32 - 1) % 3));
                let end = start.add_months(3);
                let last = end.start_of_week(week_start);
                let last = if last < end { last.add_days(7) } else { last };
                return (span(start.start_of_week(week_start), last), span(start, end));
            }
            Self::Year => span(day.start_of_year(), day.start_of_year().add_years(1)),
        };
        (exact, exact)
    }

    /// Même instant, `periods` périodes plus loin.
    pub(super) fn step(self, at: Moment, periods: i32, zone: TimeZone) -> Moment {
        match self {
            Self::Day => zone.add_days(at, i64::from(periods)),
            Self::Week => zone.add_days(at, i64::from(periods) * 7),
            Self::Month => zone.add_months(at, periods),
            Self::Quarter => zone.add_months(at, periods * 3),
            Self::Year => zone.add_months(at, periods * 12),
        }
    }
}

/// Nombre d'évènements simultanés qu'accepte une ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttScheduleMode {
    /// Une seule piste : un geste qui créerait un chevauchement est refusé.
    Single,
    /// Les évènements simultanés s'empilent et la ligne grandit.
    #[default]
    Multiple,
}

/// Que faire d'un geste qui ferait chevaucher un autre évènement de la même ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttOverlap {
    #[default]
    Allow,
    /// S'arrête au bord du voisin.
    Clamp,
    /// Annule le geste.
    Reject,
}

/// Place du titre d'une ligne qui contient plusieurs pistes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttRowAlign {
    /// En face de la première piste.
    #[default]
    Start,
    Center,
}

/// Place du titre d'une barre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttBarLabel {
    #[default]
    Inside,
    Outside,
    /// À côté seulement si la barre est trop courte.
    Auto,
}

/// Trait du quadrillage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GanttLine {
    Solid,
    Dashed,
}

/// Quadrillage : les traits entre les jours et ceux entre les lignes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GanttLines {
    pub vertical: Option<GanttLine>,
    pub horizontal: Option<GanttLine>,
}

impl GanttLines {
    pub const NONE: Self = Self { vertical: None, horizontal: None };
    pub const VERTICAL: Self = Self { vertical: Some(GanttLine::Solid), horizontal: None };
    pub const BOTH: Self = Self { vertical: Some(GanttLine::Solid), horizontal: Some(GanttLine::Solid) };
}

/// Instant au centre de l'écran à l'ouverture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttCenter {
    /// Le présent, s'il est dans la période affichée.
    #[default]
    Now,
    /// La date affichée.
    Anchor,
    At(Moment),
}

/// Ligne de l'arbre : une tâche, une personne, une salle. Ses enfants se replient sous elle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GanttResource {
    pub id: String,
    pub title: String,
    pub color: Option<String>,
    /// L'emporte sur le réglage du Gantt.
    pub schedule_mode: Option<GanttScheduleMode>,
    /// Période prévue pour toute la ligne. Sans durée, c'est un jalon.
    pub baseline: Option<MomentRange>,
    pub children: Vec<GanttResource>,
}

impl GanttResource {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), ..Self::default() }
    }

    /// Ligne qui en contient d'autres.
    pub fn group(id: impl Into<String>, title: impl Into<String>, children: impl Into<Vec<Self>>) -> Self {
        Self { children: children.into(), ..Self::new(id, title) }
    }

    /// Cherche une ligne dans l'arbre.
    pub fn find<'a>(resources: &'a [Self], id: &str) -> Option<&'a Self> {
        resources.iter().find_map(|one| if one.id == id { Some(one) } else { Self::find(&one.children, id) })
    }

    fn holds(&self, id: &str) -> bool {
        self.id == id || self.children.iter().any(|child| child.holds(id))
    }

    /// Identifiants de toutes les lignes situées sous celle-ci.
    pub(super) fn descendants(&self) -> Vec<&str> {
        self.children.iter().flat_map(|child| std::iter::once(child.id.as_str()).chain(child.descendants())).collect()
    }
}

/// Déplacement proposé d'une ligne dans l'arbre.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttReorder {
    pub resource_id: String,
    /// Nouvelle ligne parente. Vide à la racine.
    pub parent_id: Option<String>,
    /// Place parmi les enfants de ce parent, sans compter la ligne déplacée.
    pub index: usize,
    /// L'arbre, une fois la ligne déplacée.
    pub resources: Vec<GanttResource>,
}

/// Déplace une ligne. `None` si elle est inconnue, ou si elle irait dans son propre contenu.
pub(super) fn reorder(
    resources: &[GanttResource],
    id: &str,
    parent: Option<&str>,
    index: usize,
) -> Option<Vec<GanttResource>> {
    fn strip(nodes: &[GanttResource], id: &str, moved: &mut Option<GanttResource>) -> Vec<GanttResource> {
        let mut kept = Vec::new();
        for node in nodes {
            if node.id == id {
                *moved = Some(node.clone());
            } else {
                kept.push(GanttResource { children: strip(&node.children, id, moved), ..node.clone() });
            }
        }
        kept
    }
    fn children_of<'a>(nodes: &'a mut Vec<GanttResource>, id: &str) -> Option<&'a mut Vec<GanttResource>> {
        nodes
            .iter_mut()
            .find_map(|node| if node.id == id { Some(&mut node.children) } else { children_of(&mut node.children, id) })
    }
    let mut moved = None;
    let mut next = strip(resources, id, &mut moved);
    let moved = moved.filter(|moved| parent.is_none_or(|parent| !moved.holds(parent)))?;
    let into = match parent {
        Some(parent) => children_of(&mut next, parent)?,
        None => &mut next,
    };
    into.insert(index.min(into.len()), moved);
    Some(next)
}

/// Partie d'une occurrence visible dans la période affichée.
#[derive(Clone, Debug, PartialEq)]
pub struct GanttSegment {
    pub occurrence: Occurrence,
    /// Commence avant la période affichée.
    pub continues_before: bool,
    /// Se termine après la période affichée.
    pub continues_after: bool,
    /// Piste occupée dans la ligne, à partir de 0.
    pub lane: usize,
    /// Début et fin visibles, en millisecondes depuis le début de la période affichée.
    pub(super) from: i64,
    pub(super) to: i64,
}

impl GanttSegment {
    /// Partie d'une occurrence visible dans `range`, sur la première piste. [`GanttView`](super::GanttView) calcule les
    /// siennes ; celle-ci sert à une vue faite de [`GanttBar`](super::GanttBar).
    pub fn new(occurrence: Occurrence, range: MomentRange) -> Self {
        let (start, end) = (occurrence.start, occurrence.end);
        let at = |moment: Moment| (moment - range.start).clamp(0, range.length());
        Self {
            continues_before: start < range.start,
            continues_after: end > range.end,
            lane: 0,
            from: at(start),
            to: at(end),
            occurrence,
        }
    }
}

/// Fin réelle comparée à la fin prévue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GanttVariance {
    Early,
    OnTime,
    Late,
}

impl GanttVariance {
    pub(super) fn of(end: Moment, planned: Moment) -> Self {
        match end.cmp(&planned) {
            std::cmp::Ordering::Less => Self::Early,
            std::cmp::Ordering::Equal => Self::OnTime,
            std::cmp::Ordering::Greater => Self::Late,
        }
    }

    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Early => "early",
            Self::OnTime => "on-time",
            Self::Late => "late",
        }
    }
}

/// Période prévue d'un évènement. Une série n'en a pas.
pub(super) fn baseline_of(event: &ScheduleEvent) -> Option<MomentRange> {
    event.baseline.filter(|plan| plan.end >= plan.start && event.recurrence.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Wall;

    fn tree() -> Vec<GanttResource> {
        let leaf = |id: &str| GanttResource::new(id, id);
        vec![GanttResource::group("a", "A", [leaf("a1"), leaf("a2")]), GanttResource::group("b", "B", [leaf("b1")])]
    }

    fn outline(nodes: &[GanttResource]) -> String {
        let one = |node: &GanttResource| match node.children.as_slice() {
            [] => node.id.clone(),
            children => format!("{}({})", node.id, outline(children)),
        };
        nodes.iter().map(one).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn deplacements() {
        let moved = |id, parent, index| reorder(&tree(), id, parent, index).map(|next| outline(&next));
        assert_eq!(moved("a1", Some("b"), 1).as_deref(), Some("a(a2) b(b1 a1)"));
        assert_eq!(moved("a1", Some("a"), 9).as_deref(), Some("a(a2 a1) b(b1)"));
        assert_eq!(moved("b", None, 0).as_deref(), Some("b(b1) a(a1 a2)"));
        assert_eq!(moved("a", Some("a1"), 0), None, "dans son propre contenu");
        assert_eq!(moved("zz", None, 0), None);
        assert_eq!(moved("a1", Some("zz"), 0), None);
    }

    #[test]
    fn periodes() {
        let zone = TimeZone::UTC;
        let at = |text: &str| zone.moment(Wall::new(text.parse().expect("date valide"), 0, 0));
        let show = |range: MomentRange| format!("{} {}", zone.date(range.start), zone.date(range.end));
        let ranges = |scale: GanttScale| scale.ranges(at("2026-12-17").add_minutes(600), zone, 0);
        assert_eq!(show(ranges(GanttScale::Day).0), "2026-12-17 2026-12-18");
        assert_eq!(show(ranges(GanttScale::Week).0), "2026-12-13 2026-12-20");
        assert_eq!(show(ranges(GanttScale::Month).0), "2026-12-01 2027-01-01");
        let (visible, active) = ranges(GanttScale::Quarter);
        assert_eq!((show(visible), show(active)), ("2026-09-27 2027-01-03".into(), "2026-10-01 2027-01-01".into()));
        assert_eq!(show(ranges(GanttScale::Year).1), "2026-01-01 2027-01-01");
        assert_eq!(GanttScale::Quarter.step(at("2026-11-30"), 1, zone), at("2027-02-28"));
        assert_eq!(GanttScale::Week.step(at("2026-12-17"), -1, zone), at("2026-12-10"));
    }
}
