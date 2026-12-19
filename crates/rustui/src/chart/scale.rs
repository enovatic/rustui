//! Échelles et graduations, d'après d3-scale, d3-array (ISC) et Recharts (MIT).

use super::value::ChartValue;

/// Échelle d'un axe : de la valeur à la position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Scale {
    Linear {
        domain: [f64; 2],
        range: [f64; 2],
    },
    /// `band` et `point` : une place par valeur ; celle d'un `point` n'a pas de largeur.
    Band {
        domain: Vec<ChartValue>,
        starts: Vec<f64>,
        width: f64,
    },
}

impl Scale {
    pub fn linear(domain: [f64; 2], range: [f64; 2]) -> Self {
        Self::Linear { domain, range }
    }

    pub fn band(values: &[ChartValue], range: [f64; 2], point: bool) -> Self {
        let domain = unique(values);
        let n = domain.len() as f64;
        let inner = if point { 1.0 } else { 0.0 };
        let reverse = range[1] < range[0];
        let (start, stop) = if reverse { (range[1], range[0]) } else { (range[0], range[1]) };
        let step = (stop - start) / (n - inner).max(1.0);
        let start = start + (stop - start - step * (n - inner)) * 0.5;
        let mut starts: Vec<f64> = (0..domain.len()).map(|i| start + step * i as f64).collect();
        if reverse {
            starts.reverse();
        }
        Self::Band { domain, starts, width: step * (1.0 - inner) }
    }

    pub fn map(&self, value: &ChartValue) -> Option<f64> {
        match self {
            Self::Linear { .. } => value.number().map(|n| self.at(n)),
            Self::Band { domain, starts, .. } => domain.iter().position(|v| v == value).map(|i| starts[i]),
        }
    }

    /// Position d'un nombre sur une échelle linéaire.
    pub fn at(&self, n: f64) -> f64 {
        let Self::Linear { domain: [d0, d1], range: [r0, r1] } = *self else { return f64::NAN };
        let (d0, d1, r0, r1) = if d1 < d0 { (d1, d0, r1, r0) } else { (d0, d1, r0, r1) };
        let t = if d1 - d0 != 0.0 { (n - d0) / (d1 - d0) } else { 0.5 };
        r0 * (1.0 - t) + r1 * t
    }

    pub fn bandwidth(&self) -> Option<f64> {
        match self {
            Self::Linear { .. } => None,
            Self::Band { width, .. } => Some(*width),
        }
    }

    pub fn domain(&self) -> Vec<ChartValue> {
        match self {
            Self::Linear { domain, .. } => domain.iter().map(|n| ChartValue::Number(*n)).collect(),
            Self::Band { domain, .. } => domain.clone(),
        }
    }

    /// Bornes de l'échelle linéaire, dans l'ordre croissant.
    pub fn extent(&self) -> Option<[f64; 2]> {
        match self {
            Self::Linear { domain: [a, b], .. } => Some([a.min(*b), a.max(*b)]),
            Self::Band { .. } => None,
        }
    }
}

pub(crate) fn unique(values: &[ChartValue]) -> Vec<ChartValue> {
    let mut seen: Vec<ChartValue> = Vec::with_capacity(values.len());
    for value in values {
        if !seen.contains(value) {
            seen.push(value.clone());
        }
    }
    seen
}

/// Graduations rondes de d3 pour une échelle linéaire.
pub(crate) fn d3_ticks(start: f64, stop: f64, count: f64) -> Vec<f64> {
    fn spec(start: f64, stop: f64, count: f64) -> [f64; 3] {
        let step = (stop - start) / count.max(0.0);
        let power = tidy(step.log10()).floor();
        let error = step / 10f64.powf(power);
        let factor = if error >= 50f64.sqrt() {
            10.0
        } else if error >= 10f64.sqrt() {
            5.0
        } else if error >= 2f64.sqrt() {
            2.0
        } else {
            1.0
        };
        let (mut i1, mut i2, mut inc);
        if power < 0.0 {
            inc = 10f64.powf(-power) / factor;
            (i1, i2) = ((start * inc).round(), (stop * inc).round());
            if i1 / inc < start {
                i1 += 1.0;
            }
            if i2 / inc > stop {
                i2 -= 1.0;
            }
            inc = -inc;
        } else {
            inc = 10f64.powf(power) * factor;
            (i1, i2) = ((start / inc).round(), (stop / inc).round());
            if i1 * inc < start {
                i1 += 1.0;
            }
            if i2 * inc > stop {
                i2 -= 1.0;
            }
        }
        if i2 < i1 && (0.5..2.0).contains(&count) { spec(start, stop, count * 2.0) } else { [i1, i2, inc] }
    }
    if count.is_nan() || count <= 0.0 || !start.is_finite() || !stop.is_finite() {
        return vec![];
    }
    if start == stop {
        return vec![start];
    }
    let reverse = stop < start;
    let [i1, i2, inc] = if reverse { spec(stop, start, count) } else { spec(start, stop, count) };
    if i2 < i1 {
        return vec![];
    }
    let mut ticks: Vec<f64> = (0..=(i2 - i1) as usize)
        .map(|i| if inc < 0.0 { (i1 + i as f64) / -inc } else { (i1 + i as f64) * inc })
        .collect();
    if reverse {
        ticks.reverse();
    }
    ticks
}

/// Recharts calcule ses graduations en décimal : on efface l'erreur binaire après chaque opération.
fn tidy(n: f64) -> f64 {
    format!("{n:.13e}").parse().unwrap_or(n)
}

fn step_for(rough: f64, decimals: bool, correction: f64) -> f64 {
    if rough <= 0.0 {
        return 0.0;
    }
    let digits = tidy(rough.abs().log10()).floor() + 1.0;
    let power = 10f64.powf(digits);
    let scale = if digits == 1.0 { 0.1 } else { 0.05 };
    let step = tidy((tidy(tidy(rough / power) / scale).ceil() + correction) * scale);
    let step = tidy(step * power);
    if decimals { step } else { step.ceil() }
}

fn steps(start: f64, end: f64, step: f64) -> Vec<f64> {
    let mut values = vec![];
    let mut i = 0.0;
    while step > 0.0 && i < 1e5 {
        let value = tidy(start + i * step);
        if value >= end {
            break;
        }
        values.push(value);
        i += 1.0;
    }
    values
}

/// Graduations d'un axe dont une borne au moins est libre.
pub(crate) fn nice_ticks([from, to]: [f64; 2], count: usize, decimals: bool) -> Vec<f64> {
    let (min, max) = (from.min(to), from.max(to));
    let mut ticks = if min == max { around(min, count, decimals) } else { nice(min, max, count.max(2), decimals) };
    if from > to {
        ticks.reverse();
    }
    ticks
}

fn around(value: f64, count: usize, decimals: bool) -> Vec<f64> {
    let middle_index = (count as f64 - 1.0) / 2.0;
    let mut step = 1.0;
    let mut middle = value;
    if value.fract() != 0.0 && decimals {
        if value.abs() < 1.0 {
            step = 10f64.powf(tidy(value.abs().log10()).floor());
            middle = tidy(tidy(value / step).floor() * step);
        } else if value.abs() > 1.0 {
            middle = value.floor();
        }
    } else if value == 0.0 {
        middle = middle_index.floor();
    } else if !decimals {
        middle = value.floor();
    }
    (0..count).map(|i| tidy(middle + (i as f64 - middle_index.floor()) * step)).collect()
}

fn nice(min: f64, max: f64, count: usize, decimals: bool) -> Vec<f64> {
    let wanted = count as f64;
    let mut correction = 0.0;
    loop {
        let step = step_for(tidy(tidy(max - min) / (wanted - 1.0)), decimals, correction);
        let middle = if min <= 0.0 && max >= 0.0 {
            0.0
        } else {
            let middle = tidy(tidy(min + max) / 2.0);
            tidy(middle - tidy(middle % step))
        };
        let mut below = tidy(tidy(middle - min) / step).ceil();
        let mut above = tidy(tidy(max - middle) / step).ceil();
        let found = below + above + 1.0;
        if found > wanted {
            correction += 1.0;
            continue;
        }
        if found < wanted {
            if max > 0.0 {
                above += wanted - found;
            } else {
                below += wanted - found;
            }
        }
        let (first, last) = (tidy(middle - below * step), tidy(middle + above * step));
        return steps(first, last + 0.1 * step, step);
    }
}

/// Graduations d'un axe dont les deux bornes sont imposées : la dernière est toujours marquée.
pub(crate) fn fixed_ticks([from, to]: [f64; 2], count: usize, decimals: bool) -> Vec<f64> {
    let (min, max) = (from.min(to), from.max(to));
    if min == max {
        return vec![min];
    }
    let step = step_for(tidy(tidy(max - min) / (count.max(2) as f64 - 1.0)), decimals, 0.0);
    let mut ticks = steps(min, max, step);
    ticks.push(max);
    if !decimals {
        ticks.iter_mut().for_each(|tick| *tick = super::value::js_round(*tick));
    }
    if from > to {
        ticks.reverse();
    }
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_ticks_match_recharts() {
        assert_eq!(nice_ticks([0.0, 925.0], 5, true), [0.0, 250.0, 500.0, 750.0, 1000.0]);
        assert_eq!(nice_ticks([0.0, 340.0], 5, true), [0.0, 85.0, 170.0, 255.0, 340.0]);
        assert_eq!(nice_ticks([-12.0, 30.0], 5, true), [-15.0, 0.0, 15.0, 30.0, 45.0]);
        assert_eq!(nice_ticks([7.0, 7.0], 5, true), [5.0, 6.0, 7.0, 8.0, 9.0]);
        assert_eq!(fixed_ticks([0.0, 100.0], 5, false), [0.0, 25.0, 50.0, 75.0, 100.0]);
    }

    #[test]
    fn d3_ticks_match() {
        assert_eq!(d3_ticks(0.0, 100.0, 10.0).len(), 11);
        assert_eq!(d3_ticks(0.0, 1.0, 5.0), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    }

    #[test]
    fn scales_place_values() {
        let months: Vec<ChartValue> = ["a", "b", "c", "a"].into_iter().map(Into::into).collect();
        let band = Scale::band(&months, [0.0, 30.0], false);
        assert_eq!((band.map(&"b".into()), band.bandwidth()), (Some(10.0), Some(10.0)));
        let point = Scale::band(&months, [0.0, 30.0], true);
        assert_eq!((point.map(&"c".into()), point.bandwidth()), (Some(30.0), Some(0.0)));
        assert_eq!(Scale::linear([0.0, 1000.0], [199.0, 5.0]).at(250.0), 150.5);
    }
}
