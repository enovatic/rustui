//! Attributs SVG des éléments dessinés, réécrits seulement quand ils changent.

use super::value::js;
use leptos::attr::{Attribute, NamedAttributeKey, NextAttribute};
use leptos::prelude::Oco;
use leptos::tachys::renderer::Rndr;
use leptos::tachys::renderer::types::Element;

type Pairs = Vec<(&'static str, Oco<'static, str>)>;

/// Aspect d'un élément de graphique : point, graduation, étiquette, trait.
///
/// ```
/// # use rustui::ChartPaint;
/// let dot = ChartPaint::new().r(4).fill("var(--background)").stroke("var(--color-value)").stroke_width(2.5);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartPaint(Pairs);

macro_rules! setters {
    ($($(#[$doc:meta])* $name:ident = $key:literal: $kind:ty),+ $(,)?) => {
        $($(#[$doc])* pub fn $name(self, value: impl Into<$kind>) -> Self {
            self.with($key, value.into())
        })+
    };
}

impl ChartPaint {
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        fill = "fill": Text,
        fill_opacity = "fill-opacity": Text,
        filter = "filter": Text,
        font_size = "font-size": Text,
        font_weight = "font-weight": Text,
        opacity = "opacity": Text,
        /// Rayon d'un point.
        r = "r": Text,
        stroke = "stroke": Text,
        stroke_dasharray = "stroke-dasharray": Text,
        stroke_opacity = "stroke-opacity": Text,
        stroke_width = "stroke-width": Text,
        style = "style": Text,
    }

    /// Ajoute un attribut SVG qui n'a pas de méthode à son nom.
    pub fn attr(self, name: &'static str, value: impl Into<Text>) -> Self {
        self.with(name, value.into())
    }

    pub(crate) fn with(mut self, name: &'static str, Text(value): Text) -> Self {
        match self.0.iter_mut().find(|(key, _)| *key == name) {
            Some(pair) => pair.1 = value,
            None => self.0.push((name, value)),
        }
        self
    }

    pub(crate) fn maybe(self, name: &'static str, value: Option<impl Into<Text>>) -> Self {
        match value {
            Some(value) => self.with(name, value.into()),
            None => self,
        }
    }

    pub(crate) fn without(mut self, name: &str) -> Self {
        self.0.retain(|(key, _)| *key != name);
        self
    }

    /// Le même aspect, où `over` l'emporte.
    pub(crate) fn merge(self, over: &Self) -> Self {
        over.0.iter().fold(self, |paint, (name, value)| paint.with(name, Text(value.clone())))
    }

    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().find(|(key, _)| *key == name).map(|(_, value)| value.as_str())
    }

    pub(crate) fn number(&self, name: &str) -> Option<f64> {
        self.get(name)?.parse().ok()
    }
}

/// Valeur d'attribut : un texte, ou un nombre écrit comme en JavaScript.
pub struct Text(Oco<'static, str>);

impl From<&'static str> for Text {
    fn from(text: &'static str) -> Self {
        Self(text.into())
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self(text.into())
    }
}

impl From<Oco<'static, str>> for Text {
    fn from(text: Oco<'static, str>) -> Self {
        Self(text)
    }
}

impl From<f64> for Text {
    fn from(n: f64) -> Self {
        Self(js(n).into())
    }
}

impl From<i32> for Text {
    fn from(n: i32) -> Self {
        Self(n.to_string().into())
    }
}

/// Partie d'un graphique qu'on montre, qu'on cache ou dont on change l'aspect :
/// `dot=false`, `dot=true` ou `dot=ChartPaint::new().r(4)`.
#[derive(Clone, Debug, PartialEq)]
pub enum ChartPart {
    Hidden,
    Shown(ChartPaint),
}

impl ChartPart {
    pub(crate) fn paint(&self) -> Option<&ChartPaint> {
        match self {
            Self::Hidden => None,
            Self::Shown(paint) => Some(paint),
        }
    }
}

impl From<bool> for ChartPart {
    fn from(shown: bool) -> Self {
        if shown { Self::Shown(ChartPaint::new()) } else { Self::Hidden }
    }
}

impl From<ChartPaint> for ChartPart {
    fn from(paint: ChartPaint) -> Self {
        Self::Shown(paint)
    }
}

impl NextAttribute for ChartPaint {
    type Output<A: Attribute> = (Self, A);

    fn add_any_attr<A: Attribute>(self, next: A) -> Self::Output<A> {
        (self, next)
    }
}

impl Attribute for ChartPaint {
    const MIN_LENGTH: usize = 0;

    type State = (Element, Pairs);
    type AsyncOutput = Self;
    type Cloneable = Self;
    type CloneableOwned = Self;

    fn html_len(&self) -> usize {
        self.0.iter().map(|(name, value)| name.len() + value.len() + 4).sum()
    }

    fn to_html(self, buf: &mut String, _class: &mut String, _style: &mut String, _inner: &mut String) {
        for (name, value) in self.0 {
            let value = value.replace('&', "&amp;").replace('"', "&quot;");
            *buf += &format!(" {name}=\"{value}\"");
        }
    }

    fn hydrate<const FROM_SERVER: bool>(self, el: &Element) -> Self::State {
        self.build(el)
    }

    fn build(self, el: &Element) -> Self::State {
        for (name, value) in &self.0 {
            Rndr::set_attribute(el, name, value);
        }
        (el.clone(), self.0)
    }

    fn rebuild(self, (el, old): &mut Self::State) {
        for (name, value) in &self.0 {
            if old.iter().find(|(key, _)| key == name).is_none_or(|(_, before)| before != value) {
                Rndr::set_attribute(el, name, value);
            }
        }
        for (name, _) in old.iter().filter(|(name, _)| self.get(name).is_none()) {
            Rndr::remove_attribute(el, name);
        }
        *old = self.0;
    }

    fn into_cloneable(self) -> Self {
        self
    }

    fn into_cloneable_owned(self) -> Self {
        self
    }

    fn dry_resolve(&mut self) {}

    async fn resolve(self) -> Self {
        self
    }

    fn keys(&self) -> Vec<NamedAttributeKey> {
        self.0.iter().map(|(name, _)| NamedAttributeKey::Attribute((*name).into())).collect()
    }
}
