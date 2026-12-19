//! Réglages groupés du calendrier d'évènements.

use crate::overlay::Side;

/// Réglages que l'utilisateur change pendant l'usage, par exemple depuis un menu. `None` s'en remet aux props.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventCalendarViewSettings {
    /// Affiche les week-ends. Par défaut, oui.
    pub weekends: Option<bool>,
    /// Remplace la prop `week_numbers`.
    pub week_numbers: Option<bool>,
    /// Remplace la prop `now_indicator`.
    pub now_indicator: Option<bool>,
    /// Marque ou non les jours donnés par la prop `off_days`, ou les week-ends sans elle.
    pub off_days: Option<bool>,
}

/// Seuils des gestes, en pixels et en millisecondes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventCalendarActivation {
    /// Distance qui distingue un déplacement d'un clic.
    pub move_distance: f64,
    /// Distance qui distingue le tracé d'un créneau d'un clic.
    pub create_distance: f64,
    /// Durée de l'appui long, au doigt.
    pub touch_delay: f64,
    /// Mouvement admis pendant l'appui long.
    pub touch_tolerance: f64,
    /// Distance du bord à partir de laquelle la grille défile.
    pub scroll_edge: f64,
    /// Défilement maximal par image.
    pub scroll_step: f64,
}

impl Default for EventCalendarActivation {
    fn default() -> Self {
        Self {
            move_distance: 5.0,
            create_distance: 4.0,
            touch_delay: 250.0,
            touch_tolerance: 5.0,
            scroll_edge: 48.0,
            scroll_step: 15.0,
        }
    }
}

/// Infobulles de la barre de navigation. Les durées sont en millisecondes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventCalendarNavTooltips {
    pub shown: bool,
    pub side: Side,
    pub delay: f64,
    pub close_delay: f64,
    /// Temps pendant lequel la suivante s'ouvre sans attente.
    pub timeout: f64,
}

impl Default for EventCalendarNavTooltips {
    fn default() -> Self {
        Self { shown: true, side: Side::Top, delay: 600.0, close_delay: 0.0, timeout: 300.0 }
    }
}

impl EventCalendarNavTooltips {
    /// Aucune infobulle.
    pub fn none() -> Self {
        Self { shown: false, ..Self::default() }
    }
}

/// Infobulle des évènements.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventCalendarTooltip {
    pub side: Side,
    /// Attente avant l'ouverture, en millisecondes.
    pub delay: f64,
}

impl Default for EventCalendarTooltip {
    fn default() -> Self {
        Self { side: Side::Top, delay: 600.0 }
    }
}

macro_rules! classes {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        /// Classes ajoutées aux parties du calendrier d'évènements, après les siennes.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct EventCalendarClasses {
            $($(#[$doc])* pub $name: Option<&'static str>,)*
        }
    };
}

classes! {
    nav,
    nav_button,
    nav_tooltip,
    title,
    toolbar,
    view_switcher_content,
    view_switcher_label,
    view_shortcut,
    date_picker_content,
    content,
    event,
    event_tooltip,
    month_view,
    month_header,
    month_day_header,
    month_body,
    month_row,
    week_number,
    month_bar_overlay,
    month_bar,
    month_cell,
    month_cell_content,
    month_cell_footer,
    month_day_number,
    day_add_button,
    more_indicator,
    /// Liste ouverte par « +N ». Sa hauteur se règle par `[--ec-more-max-height:20rem]`.
    more_popover,
    more_popover_header,
    /// Vues graduées en heures. Largeur de la marge : `[--ec-gutter-width:5rem]`.
    time_grid,
    time_grid_header,
    time_gutter,
    time_gutter_label,
    all_day_section,
    all_day_label,
    all_day_cell,
    day_column,
    timed_chip,
    resource_header,
    agenda_view,
    agenda_day_header,
    agenda_item,
    no_events,
    drag_ghost,
    /// Copie de l'évènement qui suit le pointeur.
    drag_carry,
    drag_carry_invalid,
    drop_hint,
    drop_indicator,
    slot_draft,
    resize_handle,
    resize_grip,
}
