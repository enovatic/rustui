//! Affichage de la seule partie visible d'une longue liste : d'après TanStack Virtual (MIT, Tanner Linsley).
//!
//! Une fenêtre suit un axe : elle connaît la taille de chaque élément, mesurée ou estimée, et en déduit ceux que la
//! zone de défilement montre.

use crate::overlay::dom::{Frame, cleanup, listen, listen_scroll, observe_size, scroll_of, style_of};
use leptos::prelude::*;
use leptos::web_sys::{Event, HtmlElement, ScrollBehavior, ScrollToOptions};
use send_wrapper::SendWrapper;
use std::collections::HashMap;
use std::sync::Arc;

/// Durée au bout de laquelle un défilement demandé est abandonné, en millisecondes.
const PATIENCE: f64 = 5000.0;

/// Place donnée à l'élément vers lequel on défile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAlign {
    /// Au bord le plus proche, ou sans bouger si l'élément est déjà visible.
    #[default]
    Auto,
    Start,
    Center,
    End,
}

/// Limites des éléments : le début de chacun, puis la fin du dernier.
#[derive(Clone, Debug, PartialEq)]
struct Edges(Arc<Vec<f64>>);

impl Edges {
    fn new(sizes: &[f64]) -> Self {
        let mut at = 0.0;
        let mut edges = Vec::with_capacity(sizes.len() + 1);
        edges.push(at);
        edges.extend(sizes.iter().map(|size| {
            at += size;
            at
        }));
        Self(Arc::new(edges))
    }

    fn count(&self) -> usize {
        self.0.len() - 1
    }

    fn start(&self, at: usize) -> f64 {
        self.0[at]
    }

    fn end(&self, at: usize) -> f64 {
        self.0[at + 1]
    }

    fn total(&self) -> f64 {
        self.0[self.count()]
    }

    /// Premier et dernier éléments qui touchent la zone `[offset, offset + extent]`.
    fn visible(&self, offset: f64, extent: f64) -> Option<(usize, usize)> {
        if self.count() == 0 || extent == 0.0 {
            return None;
        }
        let last = self.count() - 1;
        let first = self.0[..=last].partition_point(|start| *start <= offset).saturating_sub(1);
        let limit = offset + extent;
        let end = (first..last).find(|at| self.end(*at) >= limit).unwrap_or(last);
        Some((first, end))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Start,
    End,
}

/// Défilement en cours vers un élément. Sa destination est recalculée tant que des tailles changent.
#[derive(Clone, Copy)]
struct Command {
    index: usize,
    align: ScrollAlign,
    /// Bord choisi au départ pour un alignement automatique.
    edge: Option<Edge>,
    target: f64,
    smooth: bool,
    stable: u8,
    started: f64,
}

/// Éléments à afficher, limites comprises, et place laissée aux autres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Span {
    pub first: usize,
    pub last: usize,
    pub before: f64,
    pub after: f64,
}

/// Fenêtre sur un axe de la zone de défilement.
#[derive(Clone, Copy)]
pub(crate) struct Window {
    horizontal: bool,
    element: RwSignal<Option<SendWrapper<HtmlElement>>>,
    /// Longueur visible de la zone, position du défilement et contenu qui suit la liste.
    extent: RwSignal<f64>,
    offset: RwSignal<f64>,
    trailing: RwSignal<f64>,
    backward: StoredValue<bool>,
    measured: RwSignal<HashMap<String, f64>>,
    edges: Memo<Edges>,
    command: StoredValue<Option<Command>>,
    frame: Frame,
}

impl Window {
    /// `sizes` donne la taille de chaque élément, d'après les mesures connues.
    pub fn new(horizontal: bool, sizes: impl Fn(&HashMap<String, f64>) -> Vec<f64> + Send + Sync + 'static) -> Self {
        let measured = RwSignal::new(HashMap::new());
        let window = Self {
            horizontal,
            element: RwSignal::new(None),
            extent: RwSignal::new(0.0),
            offset: RwSignal::new(0.0),
            trailing: RwSignal::new(0.0),
            backward: StoredValue::new(false),
            measured,
            edges: Memo::new(move |_| measured.with(|measured| Edges::new(&sizes(measured)))),
            command: StoredValue::new(None),
            frame: Frame::new(),
        };
        Effect::new(move |_| window.watch());
        window
    }

    /// Change la zone de défilement. Elle est mesurée aussitôt, pour qu'un défilement puisse être demandé ensuite.
    pub fn attach(self, element: Option<HtmlElement>) {
        let same = self.element.with_untracked(|own| own.as_deref() == element.as_ref());
        if !same {
            if let Some(el) = &element {
                self.resize(el);
            }
            self.element.set(element.map(SendWrapper::new));
        }
    }

    fn resize(self, el: &HtmlElement) {
        set(self.extent, f64::from(if self.horizontal { el.client_width() } else { el.client_height() }));
    }

    fn watch(self) {
        let Some(el) = self.element.get() else {
            self.extent.set(0.0);
            return;
        };
        let el = (*el).clone();
        let resized = {
            let el = el.clone();
            move || self.resize(&el)
        };
        resized();
        observe_size(&el, resized);
        let moved = {
            let el = el.clone();
            move || {
                let offset = self.position(&el);
                let from = self.offset.get_untracked();
                if offset != from {
                    self.backward.set_value(offset < from);
                }
                // L'original ne compte pas les colonnes épinglées : près du bord droit, il garde plus de colonnes en réserve.
                if !self.horizontal {
                    set(self.trailing, (self.reach(&el) + self.extent.get_untracked() - self.total()).max(0.0));
                }
                set(self.offset, offset);
            }
        };
        moved();
        let scrolled = listen_scroll(&el, "scroll", true, move |_: Event| moved());
        // Dès que l'utilisateur fait défiler lui-même, la destination demandée ne compte plus.
        let taken = ["wheel", "touchmove", "pointerdown", "keydown"]
            .map(|name| listen(&el, name, false, move |_: Event| self.stop()));
        cleanup(move || drop((scrolled, taken)));
        on_cleanup(move || self.stop());
    }

    fn stop(self) {
        self.command.try_set_value(None);
        self.frame.cancel();
    }

    fn sign(self, el: &HtmlElement) -> f64 {
        let reversed =
            self.horizontal && style_of(el).get_property_value("direction").is_ok_and(|direction| direction == "rtl");
        if reversed { -1.0 } else { 1.0 }
    }

    fn position(self, el: &HtmlElement) -> f64 {
        if self.horizontal { scroll_of(el, "scrollLeft") * self.sign(el) } else { scroll_of(el, "scrollTop") }
    }

    /// Plus grande position que le défilement peut atteindre.
    fn reach(self, el: &HtmlElement) -> f64 {
        f64::from(if self.horizontal {
            el.scroll_width() - el.client_width()
        } else {
            el.scroll_height() - el.client_height()
        })
    }

    fn total(self) -> f64 {
        self.edges.with_untracked(Edges::total)
    }

    /// Éléments visibles, avec `overscan` éléments de plus de chaque côté. Rien tant que la zone n'est pas mesurée.
    pub fn span(self, overscan: usize) -> Option<Span> {
        let extent = self.extent.get();
        let trailing = self.trailing.get();
        let offset = self.offset.get();
        self.edges.with(|edges| {
            // La position peut dépasser une liste qui vient de raccourcir.
            let offset = offset.min((edges.total() + trailing - extent).max(0.0));
            let (first, last) = edges.visible(offset, extent)?;
            let first = first.saturating_sub(overscan);
            let last = (last + overscan).min(edges.count() - 1);
            Some(Span { first, last, before: edges.start(first), after: edges.total() - edges.end(last) })
        })
    }

    // -------------------------------------------------------------- mesures

    /// Retient la taille réelle d'un élément. Ce qui se trouve à l'écran ne bouge pas.
    pub fn measure(self, at: usize, key: &str, size: f64) {
        let known = self.measured.with_untracked(|measured| measured.get(key).copied());
        let edges = self.edges.get_untracked();
        if at >= edges.count() || known == Some(size) {
            return;
        }
        let old = edges.end(at) - edges.start(at);
        let offset = self.offset.get_untracked();
        let above = match known {
            None => edges.start(at) < offset,
            Some(_) => edges.end(at) <= offset && !self.backward.get_value(),
        };
        self.measured.update(|measured| {
            measured.insert(key.to_string(), size);
        });
        let gliding = self.command.get_value().is_some_and(|command| command.smooth);
        if above && !gliding && size != old {
            self.write(offset + size - old, false);
        }
    }

    // -------------------------------------------------------------- défilement

    fn write(self, to: f64, smooth: bool) {
        let Some(el) = self.element.get_untracked() else { return };
        let options = ScrollToOptions::new();
        if self.horizontal {
            options.set_left(to * self.sign(&el))
        } else {
            options.set_top(to)
        }
        options.set_behavior(if smooth { ScrollBehavior::Smooth } else { ScrollBehavior::Auto });
        el.scroll_to_with_scroll_to_options(&options);
    }

    /// Bord que l'élément dépasse, donc celui où un alignement automatique l'amène.
    fn edge(self, edges: &Edges, at: usize) -> Option<Edge> {
        let (extent, offset) = (self.extent.get_untracked(), self.offset.get_untracked());
        let (start, end) = (edges.start(at), edges.end(at));
        let larger = extent > 0.0 && end - start > extent;
        if larger && start <= offset && end >= offset + extent {
            return None;
        }
        if end >= offset + extent {
            return Some(Edge::End);
        }
        (start <= offset).then_some(Edge::Start)
    }

    fn destination(self, at: usize, align: ScrollAlign, edge: Option<Edge>) -> Option<f64> {
        let el = self.element.get_untracked()?;
        let edges = self.edges.get_untracked();
        let last = edges.count().checked_sub(1)?;
        let at = at.min(last);
        let extent = self.extent.get_untracked();
        let reach = self.reach(&el);
        let (start, end) = (edges.start(at), edges.end(at));
        let align = match (align, edge) {
            (ScrollAlign::Auto, None) => return Some(self.offset.get_untracked()),
            (ScrollAlign::Auto, Some(Edge::End)) if extent <= 0.0 || end - start <= extent => ScrollAlign::End,
            (ScrollAlign::Auto, _) => ScrollAlign::Start,
            (align, _) => align,
        };
        let to = match align {
            // Ce qui suit la liste ne doit pas cacher son dernier élément.
            ScrollAlign::End if at == last => {
                if reach >= end {
                    end - extent
                } else {
                    reach
                }
            }
            ScrollAlign::End => end - extent,
            ScrollAlign::Center => start + (end - start - extent) / 2.0,
            ScrollAlign::Start | ScrollAlign::Auto => start,
        };
        Some(to.min(reach).max(0.0))
    }

    pub fn scroll_to_offset(self, to: f64, smooth: bool) {
        self.stop();
        let Some(el) = self.element.get_untracked() else { return };
        self.write(to.min(self.reach(&el)).max(0.0), smooth);
    }

    pub fn scroll_to(self, index: usize, align: ScrollAlign, smooth: bool) {
        let edge = match align {
            ScrollAlign::Auto => self.edges.with_untracked(|edges| {
                let last = edges.count().checked_sub(1)?;
                self.edge(edges, index.min(last))
            }),
            _ => None,
        };
        let Some(target) = self.destination(index, align, edge) else { return };
        let command = Command { index, align, edge, target, smooth, stable: 0, started: now() };
        self.command.set_value(Some(command));
        self.write(target, smooth);
        self.frame.request(move || self.settle());
    }

    /// Suit un défilement jusqu'à son arrivée : des lignes mesurées en chemin peuvent en déplacer la destination.
    fn settle(self) {
        let Some(mut command) = self.command.get_value() else { return };
        let target = self.destination(command.index, command.align, command.edge);
        let Some(target) = target.filter(|_| now() - command.started <= PATIENCE) else { return self.stop() };
        let distance = (target - self.offset.get_untracked()).abs();
        if target != command.target {
            command.target = target;
            command.stable = 0;
            command.smooth &= distance > self.extent.get_untracked();
            self.write(target, command.smooth);
        } else if distance < 1.01 {
            command.stable += 1;
            if command.stable >= 2 {
                return self.stop();
            }
        } else {
            command.stable = 0;
        }
        self.command.set_value(Some(command));
        self.frame.request(move || self.settle());
    }
}

fn set(signal: RwSignal<f64>, value: f64) {
    if signal.try_get_untracked().is_some_and(|last| last != value) {
        signal.set(value);
    }
}

fn now() -> f64 {
    leptos::prelude::window().performance().map(|clock| clock.now()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::Edges;

    #[test]
    fn visible_part() {
        let edges = Edges::new(&[10.0; 100]);
        assert_eq!(edges.visible(0.0, 35.0), Some((0, 3)));
        assert_eq!(edges.visible(10.0, 30.0), Some((1, 3)));
        assert_eq!(edges.visible(15.0, 30.0), Some((1, 4)));
        assert_eq!(edges.visible(990.0, 30.0), Some((99, 99)));
        assert_eq!(edges.visible(0.0, 0.0), None);
        assert_eq!(Edges::new(&[]).visible(0.0, 30.0), None);
    }

    #[test]
    fn uneven_sizes() {
        let edges = Edges::new(&[5.0, 20.0, 5.0, 40.0]);
        assert_eq!(edges.total(), 70.0);
        assert_eq!(edges.visible(24.0, 10.0), Some((1, 3)));
        assert_eq!((edges.start(2), edges.end(2)), (25.0, 30.0));
    }
}
