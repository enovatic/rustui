use super::{
    TimePickerGranularity, TimePickerHourCycle, TimePickerPeriod, TimePickerPeriodPosition, TimePickerTime,
    TimePickerUnit,
};

/// Textes du sélecteur, à traduire en partant de [`DEFAULT_TIME_PICKER_LABELS`].
///
/// ```
/// use rustui::{DEFAULT_TIME_PICKER_LABELS, TimePickerLabels};
/// const FRANCAIS: TimePickerLabels =
///     TimePickerLabels { hour: "Heures", now: "Maintenant", ..DEFAULT_TIME_PICKER_LABELS };
/// ```
#[derive(Clone, Copy)]
pub struct TimePickerLabels {
    /// Texte du bouton tant que la valeur est vide.
    pub placeholder: &'static str,
    /// En-têtes des colonnes, qui les nomment aussi.
    pub hour: &'static str,
    pub minute: &'static str,
    pub second: &'static str,
    pub period: &'static str,
    pub am: &'static str,
    pub pm: &'static str,
    pub now: &'static str,
    pub clear: &'static str,
    pub confirm: &'static str,
    /// Nom du panneau.
    pub panel: &'static str,
    /// Nom du bouton à horloge de [`TimePickerInput`](super::TimePickerInput).
    pub open_picker: &'static str,
    /// Texte d'une ligne. Sur 12 heures, l'heure arrive de 1 à 12.
    pub format_segment: fn(u32, TimePickerUnit) -> String,
    /// La valeur telle que l'affichent le bouton et le champ.
    pub format_value: fn(&TimePickerTime, &TimePickerFormatContext) -> String,
}

/// Réglages du sélecteur, pour écrire une heure.
#[derive(Clone, Copy)]
pub struct TimePickerFormatContext {
    pub hour_cycle: TimePickerHourCycle,
    pub granularity: TimePickerGranularity,
    pub period_position: TimePickerPeriodPosition,
    pub labels: TimePickerLabels,
}

pub const DEFAULT_TIME_PICKER_LABELS: TimePickerLabels = TimePickerLabels {
    placeholder: "Select time",
    hour: "Hour",
    minute: "Minute",
    second: "Second",
    period: "AM/PM",
    am: "AM",
    pm: "PM",
    now: "Now",
    clear: "Clear",
    confirm: "OK",
    panel: "Choose time",
    open_picker: "Open time picker",
    format_segment,
    format_value,
};

fn format_segment(value: u32, _: TimePickerUnit) -> String {
    format!("{value:02}")
}

/// Heure telle qu'on la lit sur 12 heures : minuit et midi s'écrivent 12.
pub(super) const fn on_twelve(hour: u32) -> u32 {
    if hour % 12 == 0 { 12 } else { hour % 12 }
}

fn format_value(time: &TimePickerTime, context: &TimePickerFormatContext) -> String {
    let TimePickerFormatContext { hour_cycle, granularity, period_position, labels } = context;
    let segment = labels.format_segment;
    let twelve = *hour_cycle == TimePickerHourCycle::H12;
    let hour = if twelve { on_twelve(time.hour) } else { time.hour };
    let mut text = format!("{}:{}", segment(hour, TimePickerUnit::Hour), segment(time.minute, TimePickerUnit::Minute));
    if *granularity == TimePickerGranularity::Second {
        text = format!("{text}:{}", segment(time.second, TimePickerUnit::Second));
    }
    if !twelve {
        return text;
    }
    let period = labels.period_name(time.period());
    match period_position {
        TimePickerPeriodPosition::Start => format!("{period} {text}"),
        TimePickerPeriodPosition::End => format!("{text} {period}"),
    }
}

impl TimePickerLabels {
    pub(super) const fn period_name(&self, period: TimePickerPeriod) -> &'static str {
        match period {
            TimePickerPeriod::Am => self.am,
            TimePickerPeriod::Pm => self.pm,
        }
    }
}
