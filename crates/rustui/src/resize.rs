//! Partage d'un groupe entre ses panneaux, d'après react-resizable-panels (MIT, Brian Vaughn).
//!
//! Toutes les tailles sont des pourcentages du groupe, dans l'ordre des panneaux.

use crate::number::to_fixed;
use std::cmp::Ordering;

/// Contraintes d'un panneau, déjà converties en pourcentages.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Limits {
    pub min: f64,
    pub max: f64,
    pub default: Option<f64>,
    pub collapsible: bool,
    pub collapsed: f64,
    /// Distance à parcourir pour replier ou déplier ; la moitié de l'écart par défaut.
    pub threshold: Option<f64>,
    pub disabled: bool,
}

impl Limits {
    /// Contraintes d'un panneau libre, ou d'un panneau qu'on ne peut pas mesurer.
    pub fn free() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            default: None,
            collapsible: false,
            collapsed: 0.0,
            threshold: None,
            disabled: false,
        }
    }

    pub fn is_collapsed_at(&self, size: f64) -> bool {
        self.collapsible && same(size, self.collapsed)
    }

    /// Taille la plus proche que le panneau accepte.
    fn fit(&self, before: f64, size: f64, even_disabled: bool) -> f64 {
        if self.disabled && !even_disabled {
            return before;
        }
        let mut size = size;
        if compare(size, self.min).is_lt() {
            size = if self.collapsible && self.falls(before, size) { self.collapsed } else { self.min };
        }
        tidy(size.min(self.max))
    }

    /// Vrai si une taille trop petite replie le panneau au lieu de le laisser à son minimum.
    fn falls(&self, before: f64, size: f64) -> bool {
        let threshold = self.threshold.unwrap_or((self.min - self.collapsed) / 2.0);
        let was_collapsed = compare(before, self.collapsed).is_le();
        let boundary = if was_collapsed { self.collapsed + threshold } else { self.min - threshold };
        let place = compare(size, boundary);
        compare(size, self.collapsed).is_le()
            || place.is_lt()
            || (self.threshold.is_some() && was_collapsed && place.is_eq())
    }
}

/// Origine d'un changement : elle décide du repli et du sort des panneaux désactivés.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Cause {
    Call,
    Key,
    Pointer,
}

/// Arrondi au millième.
pub(crate) fn tidy(size: f64) -> f64 {
    to_fixed(size, 3).parse().unwrap_or(size)
}

pub(crate) fn same(a: f64, b: f64) -> bool {
    near(a, b, 0.0)
}

fn near(a: f64, b: f64, gap: f64) -> bool {
    (tidy(a) - tidy(b)).abs() <= gap
}

pub(crate) fn compare(a: f64, b: f64) -> Ordering {
    if same(a, b) {
        Ordering::Equal
    } else if a > b {
        Ordering::Greater
    } else {
        Ordering::Less
    }
}

pub(crate) fn same_layout(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(*a, *b))
}

/// Valeur de `flex-grow`, un rien au-dessus de la fraction pour que les arrondis ne laissent pas de vide.
pub(crate) fn flex_grow(size: f64) -> f64 {
    let grow = size / 100.0 * 1.001;
    to_fixed(grow, 5).parse().unwrap_or(grow)
}

/// Tailles de départ : celles qui sont demandées, puis le reste à parts égales.
pub(crate) fn starting(limits: &[Limits]) -> Vec<f64> {
    let total: f64 = limits.iter().filter_map(|limits| limits.default).map(tidy).fold(0.0, |total, size| total + size);
    let rest = limits.iter().filter(|limits| limits.default.is_none()).count();
    let share = tidy((100.0 - total) / rest as f64);
    limits.iter().map(|limits| limits.default.map_or(share, tidy)).collect()
}

/// Ramène le total à 100 et chaque panneau dans ses limites.
pub(crate) fn validate(layout: &[f64], limits: &[Limits]) -> Vec<f64> {
    let total: f64 = layout.iter().fold(0.0, |total, size| total + size);
    let mut next = layout.to_vec();
    if !same(total, 100.0) {
        for size in &mut next {
            *size *= 100.0 / total;
        }
    }
    let mut rest = 0.0;
    for (index, limits) in limits.iter().enumerate() {
        let fitted = limits.fit(layout[index], next[index], true);
        if next[index] != fitted {
            rest += next[index] - fitted;
            next[index] = fitted;
        }
    }
    if !same(rest, 0.0) {
        for (index, limits) in limits.iter().enumerate() {
            let before = next[index];
            let fitted = limits.fit(before, before + rest, true);
            if before != fitted {
                rest -= fitted - before;
                next[index] = fitted;
                if same(rest, 0.0) {
                    break;
                }
            }
        }
    }
    next
}

/// Ramène le total à 100 sans appliquer de limites.
pub(crate) fn normalize(layout: &[f64]) -> Vec<f64> {
    validate(layout, &vec![Limits::free(); layout.len()])
}

/// Convertit des tailles mesurées pour un groupe de `from` pixels à un groupe de `to` pixels,
/// en gardant les pixels des panneaux désignés par `fixed`.
pub(crate) fn rescale(layout: &[f64], fixed: &[bool], from: f64, to: f64) -> Vec<f64> {
    if from <= 0.0 || to <= 0.0 || from == to || !fixed.contains(&true) || !fixed.contains(&false) {
        return layout.to_vec();
    }
    let mut next = layout.to_vec();
    let (mut fixed_total, mut flexible_total, mut flexible) = (0.0, 0.0, 0);
    for (index, fixed) in fixed.iter().enumerate() {
        if *fixed {
            next[index] = tidy(layout[index] / 100.0 * from / to * 100.0);
            fixed_total += next[index];
        } else {
            flexible_total += layout[index];
            flexible += 1;
        }
    }
    let rest = 100.0 - fixed_total;
    for (index, _) in fixed.iter().enumerate().filter(|(_, fixed)| !**fixed) {
        next[index] =
            tidy(if flexible_total > 0.0 { layout[index] / flexible_total * rest } else { rest / f64::from(flexible) });
    }
    next
}

/// Déplace la séparation entre deux panneaux. Les suivants cèdent leur place quand le premier est à sa limite.
pub(crate) fn shift(
    delta: f64,
    start: &[f64],
    limits: &[Limits],
    (first, second): (usize, usize),
    current: &[f64],
    cause: Cause,
) -> Vec<f64> {
    if same(delta, 0.0) {
        return start.to_vec();
    }
    let even_disabled = cause == Cause::Call;
    let mut delta = delta;
    let signed = |size: f64, delta: f64| if delta < 0.0 { 0.0 - size } else { size };
    let growing = |delta: f64| if delta < 0.0 { second } else { first };
    let shrinking = |delta: f64| if delta < 0.0 { first } else { second };

    if cause == Cause::Key {
        // Une pression déplie ou replie d'un coup, sans avoir à franchir la moitié du chemin.
        let at = &limits[growing(delta)];
        let size = start[growing(delta)];
        if at.is_collapsed_at(size) && compare(at.min - size, delta.abs()).is_gt() {
            delta = signed(at.min - size, delta);
        }
        let at = &limits[shrinking(delta)];
        let size = start[shrinking(delta)];
        if at.collapsible && same(size, at.min) && compare(size - at.collapsed, delta.abs()).is_gt() {
            delta = signed(size - at.collapsed, delta);
        }
    } else {
        let at = &limits[growing(delta)];
        let size = start[growing(delta)];
        if at.collapsible && compare(size, at.min).is_lt() && compare(size + delta.abs(), at.min).is_lt() {
            let gap = at.min - at.collapsed;
            let passed = compare(delta.abs(), at.threshold.unwrap_or(gap / 2.0));
            let opens = passed.is_gt() || (passed.is_eq() && at.threshold.is_none() && delta < 0.0);
            delta = if opens { signed(gap, delta) } else { 0.0 };
        }
    }

    // Place que les panneaux qui grandissent peuvent prendre.
    let room: f64 = {
        let outward: Box<dyn Iterator<Item = usize>> =
            if delta < 0.0 { Box::new(second..limits.len()) } else { Box::new((0..=first).rev()) };
        outward.fold(0.0, |room, index| room + (limits[index].fit(start[index], 100.0, even_disabled) - start[index]))
    };
    delta = signed(delta.abs().min(room.abs()), delta);

    let mut next = start.to_vec();
    let mut applied = 0.0;
    let giving: Box<dyn Iterator<Item = usize>> =
        if delta < 0.0 { Box::new((0..=first).rev()) } else { Box::new(second..limits.len()) };
    for index in giving {
        let left = delta.abs() - f64::abs(applied);
        let fitted = limits[index].fit(start[index], start[index] - left, even_disabled);
        if !same(start[index], fitted) {
            applied += start[index] - fitted;
            next[index] = fitted;
            if compare(applied, delta.abs()).is_ge() {
                break;
            }
        }
    }
    if next == current {
        return current.to_vec();
    }

    let pivot = growing(delta);
    let wanted = start[pivot] + applied;
    next[pivot] = limits[pivot].fit(start[pivot], wanted, even_disabled);
    if !same(next[pivot], wanted) {
        // Déplier ou replier un panneau a pu en changer un autre : le reste se répartit plus loin.
        let mut left = wanted - next[pivot];
        let outward: Box<dyn Iterator<Item = usize>> =
            if delta > 0.0 { Box::new((0..=pivot).rev()) } else { Box::new(pivot..limits.len()) };
        for index in outward {
            let before = next[index];
            let fitted = limits[index].fit(before, before + left, even_disabled);
            if !same(before, fitted) {
                left -= fitted - before;
                next[index] = fitted;
            }
            if same(left, 0.0) {
                break;
            }
        }
    }
    let total: f64 = next.iter().fold(0.0, |total, size| size + total);
    if near(total, 100.0, 0.1) { next } else { current.to_vec() }
}

/// Bornes et valeur qu'une séparation annonce aux lecteurs d'écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Announced {
    pub min: f64,
    pub max: f64,
    pub now: f64,
}

pub(crate) fn announce(layout: &[f64], limits: &[Limits], index: usize) -> Announced {
    let (size, own) = (layout[index], &limits[index]);
    let reach = |target: f64| {
        let moved = shift(target - size, layout, limits, (index, index + 1), layout, Cause::Pointer);
        validate(&moved, limits)[index]
    };
    Announced { min: reach(if own.collapsible { own.collapsed } else { own.min }), max: reach(own.max), now: size }
}

/// Donne une taille à un panneau, en prenant ou rendant la place à ses voisins les plus proches.
pub(crate) fn resize(index: usize, size: f64, before: &[f64], limits: &[Limits], partial: bool) -> Vec<f64> {
    let (count, was) = (limits.len(), before[index]);
    let (is_first, is_last) = (index == 0, index == count - 1);
    let collapsed = |at: usize, layout: &[f64]| limits[at].is_collapsed_at(layout[at]);

    // Rien avant lui ne peut grandir : le dernier panneau garde le reste.
    if is_last && size < was && (0..index).all(|at| collapsed(at, before)) {
        let mut next = before.to_vec();
        next[index] = tidy(100.0 - before[..index].iter().fold(0.0, |total, size| total + size));
        return next;
    }

    // D'abord sans replier ni déplier personne.
    let own = &limits[index];
    let target = own.fit(was, size, true);
    let mut next = before.to_vec();
    let mut left = target - was;
    let steps: &[isize] = if is_first {
        &[1]
    } else if is_last {
        &[-1]
    } else {
        &[1, -1]
    };
    for step in steps {
        for at in walk(index, *step, count) {
            if same(left, 0.0) {
                break;
            }
            let (other, size) = (&limits[at], next[at]);
            let is_stuck = if left > 0.0 { compare(size, other.min).is_le() } else { compare(size, other.max).is_ge() };
            if collapsed(at, &next) || is_stuck {
                continue;
            }
            let resized = if left > 0.0 { other.min.max(size - left) } else { other.max.min(size - left) };
            left -= size - resized;
            next[at] = tidy(resized);
        }
    }
    next[index] = tidy(target - left);
    if same(left, 0.0) || (partial && compare(next[index], own.min).is_ge()) {
        return next;
    }

    let against = |step: isize, layout: &[f64], delta: f64| {
        let open = || walk(index, step, count).filter(|at| !collapsed(*at, layout));
        let gives = |at: &usize| {
            if delta > 0.0 {
                compare(layout[*at], limits[*at].min).is_gt()
            } else {
                compare(layout[*at], limits[*at].max).is_lt()
            }
        };
        let partner = open().find(gives).or_else(|| open().next()).unwrap_or(index.wrapping_add_signed(step));
        let (delta, pivots) = if step > 0 { (delta, (index, partner)) } else { (-delta, (partner, index)) };
        shift(delta, layout, limits, pivots, layout, Cause::Call)
    };
    if count == 1 {
        return before.to_vec();
    }
    if is_first || is_last {
        return against(if is_last { -1 } else { 1 }, before, size - was);
    }
    let both = |first: isize| {
        let layout = against(first, before, size - was);
        let left = size - layout[index];
        if same(left, 0.0) { layout } else { against(-first, &layout, left) }
    };
    let disturbs = |next: &[f64]| (0..count).any(|at| at != index && collapsed(at, before) != collapsed(at, next));
    let after = both(1);
    if disturbs(&after) {
        let other = both(-1);
        if !disturbs(&other) {
            return other;
        }
    }
    after
}

/// Panneaux de plus en plus éloignés de `from`, dans une direction.
fn walk(from: usize, step: isize, count: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(from.checked_add_signed(step), move |at| at.checked_add_signed(step))
        .take_while(move |at| *at < count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn numbers(value: &Value) -> Vec<f64> {
        value.as_array().unwrap().iter().map(|size| size.as_f64().unwrap_or(f64::NAN)).collect()
    }

    fn limits_of(case: &Value) -> Vec<Limits> {
        let one = |limits: &Value| Limits {
            min: limits["min"].as_f64().unwrap(),
            max: limits["max"].as_f64().unwrap(),
            default: limits["default"].as_f64(),
            collapsible: limits["collapsible"] == Value::Bool(true),
            collapsed: limits["collapsed"].as_f64().unwrap(),
            threshold: limits["threshold"].as_f64(),
            disabled: limits["disabled"] == Value::Bool(true),
        };
        case["limits"].as_array().unwrap().iter().map(one).collect()
    }

    /// Partages relevés en exécutant react-resizable-panels (`tools/codegen/panels.mjs`).
    #[test]
    fn identique_a_react_resizable_panels() {
        let cases: Value = serde_json::from_str(include_str!("../tests/fixtures/panels.json")).unwrap();
        let mut wrong = Vec::new();
        let mut check = |case: &Value, got: &[f64], expected: &[f64]| {
            let equal = got.len() == expected.len()
                && got.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9 || !a.is_finite() && !b.is_finite());
            if !equal {
                wrong.push(format!("{case} -> {got:?}"));
            }
        };
        let of = |name: &str| cases[name].as_array().unwrap().iter();
        let index = |case: &Value, name: &str| case[name].as_u64().unwrap() as usize;
        for case in of("starting") {
            let limits = limits_of(case);
            let first = starting(&limits);
            check(case, &first, &numbers(&case["result"]));
            if !case["validated"].is_null() {
                check(case, &validate(&first, &limits), &numbers(&case["validated"]));
            }
        }
        for case in of("shift") {
            let cause = match case["cause"].as_str().unwrap() {
                "keyboard" => Cause::Key,
                "imperative-api" => Cause::Call,
                _ => Cause::Pointer,
            };
            let (start, current, first) = (numbers(&case["start"]), numbers(&case["current"]), index(case, "first"));
            let delta = case["delta"].as_f64().unwrap();
            let got = shift(delta, &start, &limits_of(case), (first, first + 1), &current, cause);
            check(case, &got, &numbers(&case["result"]));
        }
        for case in of("announce") {
            let got = announce(&numbers(&case["layout"]), &limits_of(case), index(case, "index"));
            let expected = ["min", "max", "now"].map(|name| case[name].as_f64().unwrap());
            check(case, &[got.min, got.max, got.now], &expected);
        }
        for case in of("resize") {
            let (layout, limits) = (numbers(&case["layout"]), limits_of(case));
            let size = case["size"].as_f64().unwrap();
            let got = if size == layout[index(case, "index")] {
                layout
            } else {
                validate(&resize(index(case, "index"), size, &layout, &limits, false), &limits)
            };
            check(case, &got, &numbers(&case["result"]));
        }
        for case in of("rescale") {
            let fixed: Vec<bool> =
                case["fixed"].as_array().unwrap().iter().map(|fixed| *fixed == Value::Bool(true)).collect();
            let sizes = ["from", "to"].map(|name| case[name].as_f64().unwrap());
            let got = rescale(&numbers(&case["layout"]), &fixed, sizes[0], sizes[1]);
            check(case, &got, &numbers(&case["result"]));
        }
        for case in of("grow") {
            check(case, &[flex_grow(case[0].as_f64().unwrap())], &[case[1].as_f64().unwrap()]);
        }
        assert!(wrong.is_empty(), "{} écarts, dont {}", wrong.len(), wrong[..wrong.len().min(3)].join("\n"));
    }
}
