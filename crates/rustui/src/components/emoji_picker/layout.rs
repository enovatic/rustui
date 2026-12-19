//! Géométrie de la grille : les lignes ont une hauteur connue d'avance, seules celles qui se voient sont dessinées.

use super::data::EmojiPickerEmoji;
use crate::icons::IconData;
use leptos::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

/// Marge du panneau : la recherche, les onglets, les titres et la première colonne commencent tous là.
pub(super) const PADDING: f64 = 8.0;
pub(super) const VISIBLE_ROWS: usize = 7;
pub(super) const OVERSCAN: usize = 4;
/// Hauteur supposée tant que la liste n'est pas mesurée.
pub(super) const FALLBACK_HEIGHT: f64 = 320.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmojiPickerSize {
    Sm,
    #[default]
    Default,
    Lg,
}

/// Mesures en pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tokens {
    pub cell: f64,
    pub emoji: f64,
    pub header: f64,
    /// Ce qui reste de la marge une fois compté le vide de la case autour du dessin.
    pub gutter: f64,
}

impl EmojiPickerSize {
    pub(super) const fn tokens(self) -> Tokens {
        let (cell, emoji, header) = match self {
            Self::Sm => (26.0, 16.0, 28.0),
            Self::Default => (30.0, 20.0, 28.0),
            Self::Lg => (38.0, 26.0, 32.0),
        };
        Tokens { cell, emoji, header, gutter: PADDING - (cell - emoji) / 2.0 }
    }
}

/// Icône d'un onglet : celle d'une catégorie connue, ou celle fournie par l'application.
#[derive(Clone)]
pub(super) enum TabIcon {
    Known(IconData),
    Custom(ViewFn),
}

#[derive(Clone)]
pub(super) struct Section {
    pub id: String,
    pub label: String,
    pub emojis: Vec<Arc<EmojiPickerEmoji>>,
    pub icon: TabIcon,
}

pub(super) struct LayoutSection {
    pub id: String,
    pub label: String,
    pub top: f64,
    pub height: f64,
    pub first_row: usize,
    /// Nombre d'emojis de la section.
    pub len: usize,
}

pub(super) struct LayoutRow {
    pub section: usize,
    pub top: f64,
    pub cells: Vec<Arc<EmojiPickerEmoji>>,
}

/// Ligne et colonne d'une case.
pub(super) type At = (usize, usize);

#[derive(Default)]
pub(super) struct Layout {
    pub sections: Vec<LayoutSection>,
    pub rows: Vec<LayoutRow>,
    pub height: f64,
    /// Place de chaque emoji, par section.
    positions: Vec<HashMap<String, At>>,
}

impl Layout {
    pub fn new(sections: &[Section], columns: usize, size: Tokens) -> Self {
        let mut layout = Self::default();
        let mut top = 0.0;
        for (index, section) in sections.iter().enumerate() {
            let first_row = layout.rows.len();
            let mut positions = HashMap::new();
            let mut row_top = top + size.header;
            for cells in section.emojis.chunks(columns) {
                let row = layout.rows.len();
                positions.extend(cells.iter().enumerate().map(|(col, emoji)| (emoji.id.clone(), (row, col))));
                layout.rows.push(LayoutRow { section: index, top: row_top, cells: cells.to_vec() });
                row_top += size.cell;
            }
            layout.positions.push(positions);
            layout.sections.push(LayoutSection {
                id: section.id.clone(),
                label: section.label.clone(),
                top,
                height: row_top - top,
                first_row,
                len: section.emojis.len(),
            });
            top = row_top;
        }
        layout.height = top + size.gutter;
        layout
    }

    pub fn position(&self, section: &str, id: &str) -> Option<At> {
        let index = self.sections.iter().position(|own| own.id == section)?;
        self.positions[index].get(id).copied()
    }

    pub fn emoji(&self, (row, col): At) -> Option<Arc<EmojiPickerEmoji>> {
        self.rows.get(row)?.cells.get(col).cloned()
    }

    /// Ligne affichée à cette hauteur.
    pub fn row_at(&self, offset: f64) -> usize {
        self.rows.partition_point(|row| row.top <= offset).saturating_sub(1)
    }

    pub fn section_at(&self, offset: f64) -> Option<&LayoutSection> {
        self.sections.get(self.sections.partition_point(|section| section.top <= offset).saturating_sub(1))
    }

    pub fn count(&self) -> usize {
        self.sections.iter().map(|section| section.len).sum()
    }
}
