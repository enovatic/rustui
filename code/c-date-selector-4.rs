use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(PartialEq)]
struct Language {
    name: &'static str,
    flag: &'static str,
    date_format: &'static str,
    /// 0 for Sunday.
    week_starts_on: u32,
    label: &'static str,
    placeholder: &'static str,
    i18n: DateSelectorI18n,
}

static EN: Language = Language {
    name: "English",
    flag: "🇺🇸",
    date_format: "MM/dd/yyyy",
    week_starts_on: 0,
    label: "Due date",
    placeholder: "Select a date",
    i18n: DEFAULT_DATE_SELECTOR_I18N,
};

static ES: Language = Language {
    name: "Español",
    flag: "🇪🇸",
    date_format: "dd/MM/yyyy",
    week_starts_on: 1,
    label: "Fecha de vencimiento",
    placeholder: "Seleccionar una fecha",
    i18n: DateSelectorI18n {
        select_date: "Seleccionar fecha",
        apply: "Aplicar",
        cancel: "Cancelar",
        clear: "Limpiar",
        today: "Hoy",
        is: "es",
        before: "antes de",
        after: "después de",
        between: "entre",
        day: "Día",
        month: "Mes",
        quarter: "Trimestre",
        half_year: "Semestre",
        year: "Año",
        months: [
            "Enero",
            "Febrero",
            "Marzo",
            "Abril",
            "Mayo",
            "Junio",
            "Julio",
            "Agosto",
            "Septiembre",
            "Octubre",
            "Noviembre",
            "Diciembre",
        ],
        months_short: ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic"],
        quarters: ["T1", "T2", "T3", "T4"],
        half_years: ["S1", "S2"],
        weekdays: ["Domingo", "Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado"],
        weekdays_short: ["Do", "Lu", "Ma", "Mi", "Ju", "Vi", "Sá"],
        placeholder: "Seleccionar fecha...",
        range_placeholder: "Seleccionar rango de fechas...",
    },
};

static FR: Language = Language {
    name: "Français",
    flag: "🇫🇷",
    date_format: "dd/MM/yyyy",
    week_starts_on: 1,
    label: "Date d'échéance",
    placeholder: "Sélectionner une date",
    i18n: DateSelectorI18n {
        select_date: "Sélectionner une date",
        apply: "Appliquer",
        cancel: "Annuler",
        clear: "Effacer",
        today: "Aujourd'hui",
        is: "est",
        before: "avant",
        after: "après",
        between: "entre",
        day: "Jour",
        month: "Mois",
        quarter: "Trimestre",
        half_year: "Semestre",
        year: "Année",
        months: [
            "Janvier",
            "Février",
            "Mars",
            "Avril",
            "Mai",
            "Juin",
            "Juillet",
            "Août",
            "Septembre",
            "Octobre",
            "Novembre",
            "Décembre",
        ],
        months_short: ["Jan", "Fév", "Mar", "Avr", "Mai", "Juin", "Juil", "Aoû", "Sep", "Oct", "Nov", "Déc"],
        quarters: ["T1", "T2", "T3", "T4"],
        half_years: ["S1", "S2"],
        weekdays: ["Dimanche", "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi"],
        weekdays_short: ["Di", "Lu", "Ma", "Me", "Je", "Ve", "Sa"],
        placeholder: "Sélectionner une date...",
        range_placeholder: "Sélectionner une plage de dates...",
    },
};

static DE: Language = Language {
    name: "Deutsch",
    flag: "🇩🇪",
    date_format: "dd.MM.yyyy",
    week_starts_on: 1,
    label: "Fälligkeitsdatum",
    placeholder: "Datum auswählen",
    i18n: DateSelectorI18n {
        select_date: "Datum auswählen",
        apply: "Anwenden",
        cancel: "Abbrechen",
        clear: "Löschen",
        today: "Heute",
        is: "ist",
        before: "vor",
        after: "nach",
        between: "zwischen",
        day: "Tag",
        month: "Monat",
        quarter: "Quartal",
        half_year: "Halbjahr",
        year: "Jahr",
        months: [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ],
        months_short: ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"],
        quarters: ["Q1", "Q2", "Q3", "Q4"],
        half_years: ["H1", "H2"],
        weekdays: ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"],
        weekdays_short: ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"],
        placeholder: "Datum auswählen...",
        range_placeholder: "Datumsbereich auswählen...",
    },
};

static LANGUAGES: [&Language; 4] = [&EN, &ES, &FR, &DE];

#[component]
pub fn CDateSelector4() -> impl IntoView {
    let value = RwSignal::new(None::<DateSelectorValue>);
    let draft = RwSignal::new(None::<DateSelectorValue>);
    let open = RwSignal::new(false);
    let language = RwSignal::new(&FR);
    // Each opening starts again from the applied value.
    Effect::new(move || {
        if open.get() {
            draft.set(value.get());
        }
    });
    let text = move || {
        let language = language.get();
        let text = value.get().map(|value| format_date_value(&value, &language.i18n, language.date_format));
        text.filter(|text| !text.is_empty()).unwrap_or_else(|| language.placeholder.to_string())
    };
    let apply = move |_| {
        value.set(draft.get_untracked());
        open.set(false);
    };
    let option = move |option: &'static Language| {
        view! {
            <DropdownMenuItem on:click=move |_| language.set(option) class="flex items-center gap-2">
                <span>{option.flag}</span>
                <span>{option.name}</span>
            </DropdownMenuItem>
        }
    };
    view! {
        <div class="flex h-full w-full grow flex-col items-stretch gap-4">
            <div class="flex w-full justify-end">
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)
                        .with_class("flex items-center gap-2")>
                        <span>{move || language.get().flag}</span>
                        <span>{move || language.get().name}</span>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::Start>
                        {LANGUAGES.into_iter().map(option).collect_view()}
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
            <div class="flex grow items-center justify-center">
                <Dialog open=open on_open_change=move |next| open.set(next)>
                    <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-56 justify-start")>
                        <Icon icon=lucide::CALENDAR_ICON />
                        {text}
                    </DialogTrigger>
                    <DialogContent class="sm:max-w-lg" show_close_button=false>
                        <DialogHeader>
                            <DialogTitle>{move || language.get().label}</DialogTitle>
                        </DialogHeader>
                        <DateSelector
                            value=draft
                            on_change=move |next| draft.set(Some(next))
                            i18n=Signal::derive(move || &language.get().i18n)
                            day_date_format=Signal::derive(move || language.get().date_format.to_string())
                            week_starts_on=Signal::derive(move || language.get().week_starts_on)
                        />
                        <DialogFooter>
                            <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                                {move || language.get().i18n.cancel}
                            </DialogClose>
                            <Button on:click=apply>{move || language.get().i18n.apply}</Button>
                        </DialogFooter>
                    </DialogContent>
                </Dialog>
            </div>
        </div>
    }
}
