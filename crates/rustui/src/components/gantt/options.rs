//! Réglages groupés du Gantt.

use super::layout::GanttRow;
use super::model::GanttScale;
use leptos::prelude::*;

/// Alignement du contenu d'une colonne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GanttColumnAlign {
    #[default]
    Start,
    Center,
    End,
}

/// Colonne ajoutée à l'arbre, après le nom des lignes.
#[derive(Clone)]
pub struct GanttColumn {
    pub id: String,
    pub title: String,
    /// Largeur, en pixels.
    pub width: f64,
    pub align: GanttColumnAlign,
    /// Classes des cellules, en-tête compris.
    pub class: String,
    pub render: Callback<GanttRow, AnyView>,
}

impl GanttColumn {
    pub fn new<V: IntoView + 'static>(
        id: impl Into<String>,
        title: impl Into<String>,
        render: impl Fn(GanttRow) -> V + Send + Sync + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            width: 96.0,
            align: GanttColumnAlign::Start,
            class: String::new(),
            render: Callback::new(move |row| render(row).into_any()),
        }
    }

    /// Largeur, en pixels.
    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    pub fn align(mut self, align: GanttColumnAlign) -> Self {
        self.align = align;
        self
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }
}

/// Dimensions de l'arbre, à gauche de l'axe, en pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GanttTreePanel {
    pub width: f64,
    pub min_width: f64,
    pub max_width: f64,
    /// Affiche la séparation qui change la largeur, à la souris ou au clavier.
    pub resizable: bool,
    pub name_column_width: f64,
}

impl Default for GanttTreePanel {
    fn default() -> Self {
        Self { width: 288.0, min_width: 180.0, max_width: 640.0, resizable: true, name_column_width: 208.0 }
    }
}

/// Dimensions des lignes et des barres, en rem sauf mention contraire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GanttMetrics {
    pub lane_height: f64,
    /// Écart entre les barres empilées d'une ligne.
    pub lane_gap: f64,
    /// Marge au-dessus et au-dessous des barres.
    pub row_padding: f64,
    pub min_row_height: f64,
    /// Hauteur du repère de dépôt. Une classe peut la relire dans `--gantt-ghost-height`.
    pub ghost_height: f64,
    /// Avec [`GanttBarLabel::Auto`](super::GanttBarLabel), une barre plus étroite porte son titre à côté d'elle.
    pub auto_label_min: f64,
    /// Largeur d'une colonne sans zoom, dans l'ordre de [`GanttScale::ALL`].
    pub unit_widths: [Option<f64>; 5],
    /// Largeur minimale de l'axe, en pixels.
    pub min_timeline_width: f64,
    /// Distance au bord, en pixels, à partir de laquelle le défilement ajoute une période.
    pub infinite_scroll_edge: f64,
}

impl Default for GanttMetrics {
    fn default() -> Self {
        Self {
            lane_height: 1.25,
            lane_gap: 0.1875,
            row_padding: 0.5,
            min_row_height: 2.5,
            ghost_height: 1.25,
            auto_label_min: 7.0,
            unit_widths: [None; 5],
            min_timeline_width: 200.0,
            infinite_scroll_edge: 160.0,
        }
    }
}

impl GanttMetrics {
    pub(super) fn unit_width(&self, scale: GanttScale) -> Option<f64> {
        self.unit_widths[scale as usize]
    }
}

/// Limites du zoom et pas de ses boutons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GanttZoom {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Default for GanttZoom {
    fn default() -> Self {
        Self { min: 0.5, max: 3.0, step: 0.25 }
    }
}

/// Seuils à partir desquels un appui devient un geste.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GanttActivation {
    /// Trajet de la souris avant de déplacer une barre, en pixels.
    pub move_distance: f64,
    /// Trajet de la souris avant de tracer un créneau, en pixels.
    pub create_distance: f64,
    /// Durée de l'appui long au doigt, en millisecondes.
    pub touch_delay: f64,
    /// Écart toléré pendant l'appui long, en pixels.
    pub touch_tolerance: f64,
}

impl Default for GanttActivation {
    fn default() -> Self {
        Self { move_distance: 5.0, create_distance: 4.0, touch_delay: 250.0, touch_tolerance: 5.0 }
    }
}
