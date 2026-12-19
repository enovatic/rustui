//! Réglages du carrousel, ceux d'Embla Carousel.

use super::api::CarouselApi;
use leptos::prelude::window;
use leptos::web_sys::{Event, FocusEvent, MutationRecord, ResizeObserverEntry};
use std::fmt;
use std::sync::Arc;

/// Place d'une diapositive une fois choisie.
#[derive(Clone, Default)]
pub enum CarouselAlign {
    Start,
    #[default]
    Center,
    End,
    /// Écart au bord de départ, calculé. À créer avec [`CarouselAlign::custom`].
    Custom(Arc<dyn Fn(f64, f64, usize) -> f64 + Send + Sync>),
}

impl CarouselAlign {
    /// `measure` reçoit la taille visible, celle du groupe de diapositives et son rang.
    pub fn custom(measure: impl Fn(f64, f64, usize) -> f64 + Send + Sync + 'static) -> Self {
        Self::Custom(Arc::new(measure))
    }
}

impl PartialEq for CarouselAlign {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Start, Self::Start) | (Self::Center, Self::Center) | (Self::End, Self::End) => true,
            (Self::Custom(a), Self::Custom(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// Ce que devient l'espace vide avant la première diapositive et après la dernière. Sans effet en boucle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselContain {
    /// Il reste.
    Off,
    /// Il disparaît, et les positions devenues identiques avec lui.
    #[default]
    TrimSnaps,
    /// Il disparaît, mais chaque diapositive garde sa position.
    KeepSnaps,
}

/// Nombre de diapositives parcourues ensemble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselGroup {
    Count(usize),
    /// Autant que la zone visible en montre en entier.
    Auto,
}

impl Default for CarouselGroup {
    fn default() -> Self {
        Self::Count(1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselDirection {
    #[default]
    Ltr,
    Rtl,
}

/// Réaction du carrousel à un évènement : toujours, jamais, ou selon le cas.
pub enum CarouselWatch<E: ?Sized> {
    On,
    Off,
    /// À créer avec [`CarouselWatch::when`].
    When(Arc<dyn Fn(CarouselApi, &E) -> bool + Send + Sync>),
}

impl<E: ?Sized> CarouselWatch<E> {
    /// Ne réagit que si `wanted` répond vrai.
    pub fn when(wanted: impl Fn(CarouselApi, &E) -> bool + Send + Sync + 'static) -> Self {
        Self::When(Arc::new(wanted))
    }

    pub(super) fn is_off(&self) -> bool {
        matches!(self, Self::Off)
    }

    pub(super) fn allows(&self, api: CarouselApi, event: &E) -> bool {
        match self {
            Self::On => true,
            Self::Off => false,
            Self::When(wanted) => wanted(api, event),
        }
    }
}

impl<E: ?Sized> Clone for CarouselWatch<E> {
    fn clone(&self) -> Self {
        match self {
            Self::On => Self::On,
            Self::Off => Self::Off,
            Self::When(wanted) => Self::When(wanted.clone()),
        }
    }
}

impl<E: ?Sized> PartialEq for CarouselWatch<E> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::On, Self::On) | (Self::Off, Self::Off) => true,
            (Self::When(a), Self::When(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl<E: ?Sized> From<bool> for CarouselWatch<E> {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// Réglages appliqués tant qu'une requête média est vraie.
///
/// ```
/// # use rustui::*;
/// let options = CarouselOptions {
///     breakpoints: vec![CarouselBreakpoint::new("(min-width: 768px)", |options: &mut CarouselOptions| {
///         options.slides_to_scroll = CarouselGroup::Count(2);
///     })],
///     ..CarouselOptions::default()
/// };
/// ```
pub struct CarouselBreakpoint<O = CarouselOptions> {
    pub query: String,
    apply: Arc<dyn Fn(&mut O) + Send + Sync>,
}

impl<O> CarouselBreakpoint<O> {
    pub fn new(query: impl Into<String>, apply: impl Fn(&mut O) + Send + Sync + 'static) -> Self {
        Self { query: query.into(), apply: Arc::new(apply) }
    }

    /// `options`, modifiés par les requêtes vraies, dans l'ordre.
    pub(super) fn resolve(list: &[Self], options: &O) -> O
    where
        O: Clone,
    {
        let matches = |query: &str| window().match_media(query).ok().flatten().is_some_and(|media| media.matches());
        let mut options = options.clone();
        for breakpoint in list.iter().filter(|breakpoint| matches(&breakpoint.query)) {
            (breakpoint.apply)(&mut options);
        }
        options
    }
}

impl<O> Clone for CarouselBreakpoint<O> {
    fn clone(&self) -> Self {
        Self { query: self.query.clone(), apply: self.apply.clone() }
    }
}

impl<O> PartialEq for CarouselBreakpoint<O> {
    fn eq(&self, other: &Self) -> bool {
        self.query == other.query && Arc::ptr_eq(&self.apply, &other.apply)
    }
}

impl<O> fmt::Debug for CarouselBreakpoint<O> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("CarouselBreakpoint").field(&self.query).finish()
    }
}

/// Réglages d'un [`Carousel`](super::Carousel).
#[derive(Clone, PartialEq)]
pub struct CarouselOptions {
    /// Faux : rien n'est mis en place, les diapositives restent à leur place d'origine.
    pub active: bool,
    pub align: CarouselAlign,
    pub contain_scroll: CarouselContain,
    /// Sens de lecture du contenu. `Rtl` demande aussi `dir="rtl"` sur la page ou autour du carrousel.
    pub direction: CarouselDirection,
    pub slides_to_scroll: CarouselGroup,
    /// Part visible, de 0 à 1, à partir de laquelle une diapositive compte parmi celles affichées.
    pub in_view_threshold: f64,
    /// Glisse librement au lieu de s'arrêter sur une diapositive.
    pub drag_free: bool,
    /// Déplacement, en pixels, au-delà duquel un geste n'est plus un clic.
    pub drag_threshold: f64,
    /// Revient au début après la fin. Ignoré s'il n'y a pas assez de diapositives pour remplir la zone.
    pub r#loop: bool,
    /// Un geste vif peut passer plusieurs diapositives.
    pub skip_snaps: bool,
    /// Lenteur du défilement, sans unité ; les valeurs usuelles vont de 20 à 60.
    pub duration: f64,
    pub start_index: usize,
    /// Sélecteur de l'élément qui contient les diapositives. Sans lui, le premier enfant de la zone visible.
    pub container: Option<String>,
    /// Sélecteur des diapositives. Sans lui, tous les enfants du conteneur.
    pub slides: Option<String>,
    /// Souris et doigt. Reçoit l'évènement `mousedown` ou `touchstart`.
    pub watch_drag: CarouselWatch<Event>,
    /// Nouvelles mesures quand une taille change.
    pub watch_resize: CarouselWatch<[ResizeObserverEntry]>,
    /// Nouvelles mesures quand une diapositive est ajoutée ou retirée.
    pub watch_slides: CarouselWatch<[MutationRecord]>,
    /// Défilement jusqu'à la diapositive qui reçoit le focus par la touche Tab.
    pub watch_focus: CarouselWatch<FocusEvent>,
    pub breakpoints: Vec<CarouselBreakpoint>,
}

impl Default for CarouselOptions {
    fn default() -> Self {
        Self {
            active: true,
            align: CarouselAlign::Center,
            contain_scroll: CarouselContain::TrimSnaps,
            direction: CarouselDirection::Ltr,
            slides_to_scroll: CarouselGroup::Count(1),
            in_view_threshold: 0.0,
            drag_free: false,
            drag_threshold: 10.0,
            r#loop: false,
            skip_snaps: false,
            duration: 25.0,
            start_index: 0,
            container: None,
            slides: None,
            watch_drag: CarouselWatch::On,
            watch_resize: CarouselWatch::On,
            watch_slides: CarouselWatch::On,
            watch_focus: CarouselWatch::On,
            breakpoints: Vec::new(),
        }
    }
}
