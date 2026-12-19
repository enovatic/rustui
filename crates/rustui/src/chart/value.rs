//! Données d'un graphique : des lignes de valeurs nommées.

use leptos::prelude::Oco;
use std::sync::Arc;

/// Valeur d'une case : nombre, texte, ou rien.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ChartValue {
    #[default]
    Empty,
    Number(f64),
    Text(Oco<'static, str>),
}

impl ChartValue {
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
}

/// Le texte tel que JavaScript l'écrirait : `300`, `12.5`, `Jan`.
impl std::fmt::Display for ChartValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => Ok(()),
            Self::Number(n) => f.write_str(&js(*n)),
            Self::Text(text) => f.write_str(text),
        }
    }
}

impl From<&'static str> for ChartValue {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for ChartValue {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl<T: Into<ChartValue>> From<Option<T>> for ChartValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Into::into)
    }
}

macro_rules! numbers {
    ($($kind:ty)*) => { $(impl From<$kind> for ChartValue {
        fn from(n: $kind) -> Self {
            Self::Number(f64::from(n))
        }
    })* };
}
numbers! { f64 f32 i32 u32 i16 u16 i8 u8 }

/// Une ligne de données. Les clés servent à `data_key`, `name_key` et `color` ; `fill` colore la part d'un camembert.
///
/// ```
/// # use rustui::ChartRow;
/// let row = ChartRow::new([("month", "Jan".into()), ("desktop", 300.into())]);
/// assert_eq!(row.get("desktop").number(), Some(300.0));
/// ```
#[derive(Clone, Debug, Default)]
pub struct ChartRow(Arc<[(Oco<'static, str>, ChartValue)]>);

impl ChartRow {
    pub fn new<K: Into<Oco<'static, str>>>(cells: impl IntoIterator<Item = (K, ChartValue)>) -> Self {
        Self(cells.into_iter().map(|(key, value)| (key.into(), value)).collect())
    }

    pub fn get(&self, key: &str) -> ChartValue {
        self.0.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone()).unwrap_or_default()
    }

    /// La même ligne avec une case de plus, ou changée.
    pub(crate) fn with(&self, key: &'static str, value: ChartValue) -> Self {
        let others = self.0.iter().filter(|(name, _)| name != key).cloned();
        Self(others.chain([(key.into(), value)]).collect())
    }

    pub(crate) fn text(&self, key: &str) -> Option<String> {
        match self.get(key) {
            ChartValue::Text(text) => Some(text.to_string()),
            _ => None,
        }
    }

    /// La même ligne, valeurs partagées comprises.
    pub(crate) fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl PartialEq for ChartRow {
    fn eq(&self, other: &Self) -> bool {
        self.is(other) || self.0 == other.0
    }
}

/// Lignes de données d'un graphique : les clés une fois, puis une ligne de valeurs par entrée.
///
/// ```
/// let data = rustui::chart_rows! {
///     month, desktop, mobile;
///     "Jan", 300, 120;
///     "Feb", 550, 210;
/// };
/// assert_eq!(data[1].get("mobile").number(), Some(210.0));
/// ```
#[macro_export]
macro_rules! chart_rows {
    ($($key:ident),+ $(,)?; $($rows:tt)+) => {
        $crate::chart_rows!(@rows [$(stringify!($key)),+] $($rows)+)
    };
    (@rows $keys:tt $($($value:expr),+ $(,)?);+ $(;)?) => {
        ::std::vec![$($crate::ChartRow::new($keys.into_iter().zip([$($crate::ChartValue::from($value)),+]))),+]
    };
}

/// Nombre écrit comme en JavaScript, pour des attributs identiques à ceux de l'original.
pub(crate) fn js(n: f64) -> String {
    // Une position nulle peut être négative ; JavaScript ne le montre pas.
    if n == 0.0 {
        return "0".into();
    }
    let size = n.abs();
    if (1e-6..1e21).contains(&size) {
        return n.to_string();
    }
    let text = format!("{n:e}");
    if size >= 1e21 { text.replace('e', "e+") } else { text }
}

/// `Math.round` de JavaScript : les demis montent.
pub(crate) fn js_round(n: f64) -> f64 {
    let floor = n.floor();
    if n - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// Arrondi à quatre décimales des tracés de Recharts.
pub(crate) fn round4(n: f64) -> f64 {
    js_round(n * 1e4) / 1e4 + 0.0
}

/// Valeur intermédiaire d'une animation.
pub(crate) fn interpolate(from: f64, to: f64, t: f64) -> f64 {
    round4(from + t * (to - from))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_like_javascript() {
        assert_eq!(js(300.0), "300");
        assert_eq!(js(-0.0), "0");
        assert_eq!(js(21.916666666666668), "21.916666666666668");
        assert_eq!(js(1e-7), "1e-7");
        assert_eq!(js(1.5e21), "1.5e+21");
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(round4(8.38333333), 8.3833);
    }
}
