//! Instants et fuseaux horaires, pour les composants de planification.

use super::{Date, DateLocale, locale, text};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::ops::{Add, Sub};
use std::sync::{LazyLock, Mutex};

const MINUTE: i64 = 60_000;
const DAY: i64 = 86_400_000;
/// Aucun fuseau ne change de décalage en dehors des quarts d'heure.
const QUARTER: i64 = 15 * MINUTE;

/// Instant précis, le même partout dans le monde. L'heure qu'il est dépend du [`TimeZone`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(i64);

impl Moment {
    /// Instant d'après les millisecondes écoulées depuis le 1er janvier 1970 à minuit UTC.
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// Millisecondes écoulées depuis le 1er janvier 1970 à minuit UTC.
    pub const fn millis(self) -> i64 {
        self.0
    }

    /// Instant présent.
    pub fn now() -> Self {
        #[cfg(target_arch = "wasm32")]
        return Self(js_sys::Date::now() as i64);
        #[cfg(not(target_arch = "wasm32"))]
        Self(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_millis() as i64),
        )
    }

    pub const fn add_minutes(self, minutes: i64) -> Self {
        Self(self.0 + minutes * MINUTE)
    }

    /// Minutes entières de `other` à cet instant.
    pub const fn minutes_since(self, other: Self) -> i64 {
        (self.0 - other.0) / MINUTE
    }

    /// Écriture ISO 8601 en UTC, par exemple `2026-12-19T13:00:00.000Z`.
    pub fn to_iso(self) -> String {
        let Wall { date, time } = TimeZone::UTC.wall(self);
        let (seconds, millis) = (time / 1000, time % 1000);
        format!("{date}T{:02}:{:02}:{:02}.{millis:03}Z", seconds / 3600, seconds / 60 % 60, seconds % 60)
    }
}

impl Add<i64> for Moment {
    type Output = Self;

    /// Avance de `millis` millisecondes.
    fn add(self, millis: i64) -> Self {
        Self(self.0 + millis)
    }
}

impl Sub for Moment {
    type Output = i64;

    /// Millisecondes entre deux instants.
    fn sub(self, other: Self) -> i64 {
        self.0 - other.0
    }
}

/// Date et heure qu'affiche l'horloge d'un fuseau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Wall {
    pub date: Date,
    /// Millisecondes depuis minuit, à l'horloge.
    pub time: i64,
}

impl Wall {
    /// Date et heure à la minute. Les heures au-delà de 23 débordent sur les jours suivants.
    pub const fn new(date: Date, hour: i64, minute: i64) -> Self {
        Self { date, time: 0 }.plus((hour * 60 + minute) * MINUTE)
    }

    const fn plus(self, millis: i64) -> Self {
        let time = self.time + millis;
        Self { date: self.date.add_days(time.div_euclid(DAY)), time: time.rem_euclid(DAY) }
    }

    pub const fn hour(self) -> u32 {
        (self.time / 3_600_000) as u32
    }

    pub const fn minute(self) -> u32 {
        (self.time / MINUTE % 60) as u32
    }

    /// Minutes depuis minuit.
    pub const fn minutes(self) -> i64 {
        self.time / MINUTE
    }

    /// Met la date et l'heure en forme en anglais, par exemple `"MMM d, h:mm a"`. Voir [`Wall::format_in`].
    pub fn format(self, pattern: &str) -> String {
        self.format_in(pattern, &locale::EN_US)
    }

    /// Met la date et l'heure en forme avec les motifs de date-fns : ceux de [`Date::format_in`], plus `H` et `h` pour
    /// l'heure sur 24 et sur 12, `m` pour les minutes, `s` pour les secondes et `a` pour AM ou PM.
    pub fn format_in(self, pattern: &str, locale: &DateLocale) -> String {
        text::format(self.date, Some(self.time), pattern, locale)
    }

    /// Ces chiffres lus comme une heure UTC, en millisecondes.
    const fn as_utc(self) -> i64 {
        self.date.number() * DAY + self.time
    }

    const fn from_utc(millis: i64) -> Self {
        Self { date: super::civil_from_days(millis.div_euclid(DAY)), time: millis.rem_euclid(DAY) }
    }
}

/// Fuseau horaire de la base IANA.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeZone(Option<&'static str>);

impl TimeZone {
    pub const UTC: Self = Self(Some("UTC"));
    /// Fuseau du navigateur ou, pendant le rendu sur le serveur, celui de la machine.
    pub const LOCAL: Self = Self(None);

    /// Fuseau d'après son nom IANA, par exemple `Europe/Brussels`. `None` s'il n'existe pas.
    pub fn named(name: &str) -> Option<Self> {
        // Un nom sert pendant toute la vie de l'application : il n'est gardé qu'une fois.
        static NAMES: LazyLock<Mutex<BTreeSet<&'static str>>> = LazyLock::new(Mutex::default);
        if name == "UTC" {
            return Some(Self::UTC);
        }
        let mut names = NAMES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(known) = names.get(name) {
            return Some(Self(Some(known)));
        }
        if !source::exists(name) {
            return None;
        }
        let name: &'static str = Box::leak(name.into());
        names.insert(name);
        Some(Self(Some(name)))
    }

    /// Nom IANA du fuseau.
    pub fn name(self) -> String {
        self.0.map_or_else(source::local_name, str::to_string)
    }

    /// Décalage avec UTC à cet instant, en millisecondes. Positif à l'est.
    pub fn offset(self, moment: Moment) -> i64 {
        thread_local! {
            static KNOWN: RefCell<HashMap<(TimeZone, i64), i64>> = RefCell::default();
        }
        if self == Self::UTC {
            return 0;
        }
        let key = (self, moment.0.div_euclid(QUARTER));
        if let Some(offset) = KNOWN.with_borrow(|known| known.get(&key).copied()) {
            return offset;
        }
        let offset = source::offset(self.0, moment.0);
        KNOWN.with_borrow_mut(|known| {
            if known.len() > 20_000 {
                known.clear();
            }
            known.insert(key, offset);
        });
        offset
    }

    /// Date et heure de l'horloge à cet instant.
    pub fn wall(self, moment: Moment) -> Wall {
        Wall::from_utc(moment.0 + self.offset(moment))
    }

    /// Jour qu'il est à cet instant.
    pub fn date(self, moment: Moment) -> Date {
        self.wall(moment).date
    }

    /// Instant où l'horloge affiche cette date et cette heure. Une heure sautée au passage à l'heure d'été est
    /// repoussée d'autant, et d'une heure répétée à l'automne, c'est la première qui compte : comme en JavaScript.
    pub fn moment(self, wall: Wall) -> Moment {
        let utc = wall.as_utc();
        let before = self.offset(Moment(utc - DAY));
        let first = Moment(utc - before);
        if self.offset(first) == before {
            return first;
        }
        let after = self.offset(Moment(utc + DAY));
        let second = Moment(utc - after);
        // Ni l'un ni l'autre ne tombe juste pour une heure sautée : elle se lit avec l'ancien décalage.
        if self.offset(second) == after { second } else { first }
    }

    /// Instant où commence ce jour.
    pub fn midnight(self, date: Date) -> Moment {
        self.moment(Wall { date, time: 0 })
    }

    /// Début du jour qui contient cet instant.
    pub fn start_of_day(self, moment: Moment) -> Moment {
        self.midnight(self.date(moment))
    }

    /// Même heure à l'horloge, `days` jours plus tard.
    pub fn add_days(self, moment: Moment, days: i64) -> Moment {
        self.shift(moment, |date| date.add_days(days))
    }

    /// Même heure et même jour `months` mois plus tard, ou le dernier jour du mois s'il est plus court.
    pub fn add_months(self, moment: Moment, months: i32) -> Moment {
        self.shift(moment, |date| date.add_months(months))
    }

    fn shift(self, moment: Moment, to: impl FnOnce(Date) -> Date) -> Moment {
        let Wall { date, time } = self.wall(moment);
        self.moment(Wall { date: to(date), time })
    }

    /// Durée du jour en minutes : 1380 ou 1500 quand l'heure change.
    pub fn day_minutes(self, date: Date) -> i64 {
        self.midnight(date.add_days(1)).minutes_since(self.midnight(date))
    }
}

/// Décalages, lus dans le navigateur.
#[cfg(target_arch = "wasm32")]
mod source {
    use js_sys::{Array, Intl, Object, Reflect};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use wasm_bindgen::{JsCast, JsValue};

    /// Outil de mise en forme qui donne l'heure d'un fuseau en chiffres. `None` si le fuseau n'existe pas.
    fn clock(name: &str) -> Option<Intl::DateTimeFormat> {
        let options = Object::new();
        for (key, value) in [
            ("timeZone", name),
            ("hourCycle", "h23"),
            ("year", "numeric"),
            ("month", "numeric"),
            ("day", "numeric"),
            ("hour", "numeric"),
            ("minute", "numeric"),
            ("second", "numeric"),
        ] {
            Reflect::set(&options, &key.into(), &value.into()).ok()?;
        }
        // Un nom inconnu lève une erreur : l'appel passe par `Reflect::construct`, qui la rend.
        let intl = Reflect::get(&js_sys::global(), &"Intl".into()).ok()?;
        let class = Reflect::get(&intl, &"DateTimeFormat".into()).ok()?;
        let made =
            Reflect::construct(class.unchecked_ref::<js_sys::Function>(), &Array::of2(&"en-US".into(), &options));
        made.ok().map(JsCast::unchecked_into)
    }

    pub(super) fn exists(name: &str) -> bool {
        clock(name).is_some()
    }

    pub(super) fn local_name() -> String {
        let options = Intl::DateTimeFormat::new(&Array::new(), &Object::new()).resolved_options();
        Reflect::get(&options, &"timeZone".into()).ok().and_then(|name| name.as_string()).unwrap_or_default()
    }

    pub(super) fn offset(name: Option<&'static str>, millis: i64) -> i64 {
        thread_local! {
            static CLOCKS: RefCell<HashMap<&'static str, Option<Intl::DateTimeFormat>>> = RefCell::default();
        }
        let date = js_sys::Date::new(&JsValue::from_f64(millis as f64));
        let Some(name) = name else { return -(date.get_timezone_offset() * 60_000.0) as i64 };
        let clock = CLOCKS.with_borrow_mut(|clocks| clocks.entry(name).or_insert_with(|| clock(name)).clone());
        let Some(clock) = clock else { return 0 };
        let [mut year, mut month, mut day, mut hour, mut minute, mut second] = [0.0; 6];
        for part in clock.format_to_parts(&date) {
            let read = |key: &str| Reflect::get(&part, &key.into()).ok().and_then(|value| value.as_string());
            let (Some(kind), Some(value)) = (read("type"), read("value")) else { continue };
            let Ok(value) = value.parse::<f64>() else { continue };
            match kind.as_str() {
                "year" => year = value,
                "month" => month = value,
                "day" => day = value,
                "hour" => hour = value,
                "minute" => minute = value,
                "second" => second = value,
                _ => {}
            }
        }
        let shown = js_sys::Date::utc(year, month - 1.0);
        let shown = shown + (day - 1.0) * 86_400_000.0 + hour * 3_600_000.0 + minute * 60_000.0 + second * 1000.0;
        shown as i64 - millis.div_euclid(1000) * 1000
    }
}

/// Décalages, lus dans la base de fuseaux du système ou celle de `jiff`.
#[cfg(not(target_arch = "wasm32"))]
mod source {
    use jiff::{Timestamp, tz};
    use std::sync::LazyLock;

    static LOCAL: LazyLock<tz::TimeZone> = LazyLock::new(tz::TimeZone::system);

    pub(super) fn exists(name: &str) -> bool {
        tz::TimeZone::get(name).is_ok()
    }

    pub(super) fn local_name() -> String {
        LOCAL.iana_name().unwrap_or("UTC").to_string()
    }

    pub(super) fn offset(name: Option<&'static str>, millis: i64) -> i64 {
        let Ok(at) = Timestamp::from_millisecond(millis) else { return 0 };
        let zone = match name {
            Some(name) => tz::TimeZone::get(name).unwrap_or(tz::TimeZone::UTC),
            None => LOCAL.clone(),
        };
        i64::from(zone.to_offset(at).seconds()) * 1000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, hour: i64, minute: i64) -> Wall {
        Wall::new(text.parse().expect("date valide"), hour, minute)
    }

    #[test]
    fn aller_retour() {
        let brussels = TimeZone::named("Europe/Brussels").expect("fuseau connu");
        let wall = at("2026-12-19", 14, 5);
        let moment = brussels.moment(wall);
        assert_eq!(moment.to_iso(), "2026-12-19T13:05:00.000Z");
        assert_eq!(brussels.wall(moment), wall);
        assert_eq!(brussels.wall(moment).format("EEE d MMM, h:mm a / H:mm"), "Sat 19 Dec, 2:05 PM / 14:05");
        assert_eq!(at("2026-01-01", 0, 0).format("h a"), "12 AM");
        assert_eq!(TimeZone::named("Europe/Nulle_part"), None);
        assert_eq!(at("2026-12-31", 24, 30), at("2027-01-01", 0, 30));
    }

    #[test]
    fn changements_d_heure() {
        let paris = TimeZone::named("Europe/Paris").expect("fuseau connu");
        let spring = "2026-03-29".parse().expect("date valide");
        assert_eq!(paris.day_minutes(spring), 23 * 60);
        assert_eq!(paris.day_minutes("2026-10-25".parse().expect("date valide")), 25 * 60);
        // 2 h 30 n'existe pas ce jour-là : c'est 3 h 30.
        assert_eq!(paris.wall(paris.moment(at("2026-03-29", 2, 30))), at("2026-03-29", 3, 30));
        // 2 h 30 a lieu deux fois : la première est à l'heure d'été.
        assert_eq!(paris.moment(at("2026-10-25", 2, 30)).to_iso(), "2026-10-25T00:30:00.000Z");
        let eve = paris.moment(at("2026-03-28", 9, 0));
        assert_eq!(paris.wall(paris.add_days(eve, 1)), at("2026-03-29", 9, 0));
        assert_eq!(paris.add_days(eve, 1) - eve, 23 * 3_600_000);
        assert_eq!(paris.wall(paris.add_months(paris.moment(at("2026-01-31", 8, 0)), 1)), at("2026-02-28", 8, 0));
        let new_york = TimeZone::named("America/New_York").expect("fuseau connu");
        assert_eq!(new_york.wall(new_york.moment(at("2026-03-08", 2, 30))), at("2026-03-08", 3, 30));
        assert_eq!(new_york.moment(at("2026-11-01", 1, 30)).to_iso(), "2026-11-01T05:30:00.000Z");
    }
}
