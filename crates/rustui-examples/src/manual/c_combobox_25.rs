use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

/// Choosing it clears the date.
const NO_DATE: &str = "no-date";
/// Choosing it opens the calendar.
const CUSTOM_DATE: &str = "custom-date";

#[derive(Clone, Copy, PartialEq)]
struct Preset {
    id: &'static str,
    label: &'static str,
    date: Date,
}

#[derive(Clone, Copy, PartialEq)]
enum Chosen {
    Preset(Preset),
    Custom(Date),
}

impl Chosen {
    fn date(self) -> Date {
        match self {
            Self::Preset(preset) => preset.date,
            Self::Custom(date) => date,
        }
    }
}

#[component]
pub fn CCombobox25() -> impl IntoView {
    let today = Date::today();
    let presets = presets(today);
    let value = RwSignal::new(None::<Chosen>);
    let picker_open = RwSignal::new(false);
    let draft = RwSignal::new(Some(today.add_days(1)));
    let items: Vec<_> = [(NO_DATE, "No date")]
        .into_iter()
        .chain(presets.map(|preset| (preset.id, preset.label)))
        .chain([(CUSTOM_DATE, "Custom date...")])
        .collect();
    // A custom date matches no line of the list.
    let active = move || match value.get() {
        None => NO_DATE,
        Some(Chosen::Preset(preset)) => preset.id,
        Some(Chosen::Custom(_)) => "",
    };
    let choose = move |id: String| match id.as_str() {
        "" => {}
        NO_DATE => value.set(None),
        CUSTOM_DATE => {
            draft.set(Some(value.get_untracked().map_or(today.add_days(1), Chosen::date)));
            // The list closes first, then gives way to the dialog.
            request_animation_frame(move || picker_open.set(true));
        }
        id => value.set(presets.into_iter().find(|preset| preset.id == id).map(Chosen::Preset)),
    };
    let confirm = move |_| {
        if let Some(date) = draft.get_untracked() {
            value.set(Some(Chosen::Custom(date)));
            picker_open.set(false);
        }
    };
    let option = |preset: Preset| {
        view! {
            <ComboboxItem value=preset.id>
                <span class="flex w-full min-w-0 items-center justify-between gap-3">
                    {row(lucide::CALENDAR_ICON, preset.label)}
                    <span class="text-muted-foreground shrink-0 text-[13px] tabular-nums">
                        {preset.date.format("dd/MM/yyyy")}
                    </span>
                </span>
            </ComboboxItem>
        }
    };
    view! {
        <Field class="max-w-xs">
            <Combobox
                items=items
                value=Signal::derive(move || active().to_string())
                on_value_change=choose
                auto_highlight=true
            >
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    {move || match value.get() {
                        None => {
                            view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Icon icon=lucide::CALENDAR_ICON class="size-4 shrink-0 text-muted-foreground" />
                                    <span class="text-muted-foreground truncate">"Set start"</span>
                                </span>
                            }
                                .into_any()
                        }
                        Some(Chosen::Preset(preset)) => {
                            row(lucide::CALENDAR_ICON, preset.label).into_any()
                        }
                        Some(Chosen::Custom(date)) => row(lucide::CALENDAR_ICON, date.format("MMM d")).into_any(),
                    }}
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxList>
                        <ComboboxItem value=NO_DATE>{row(lucide::CALENDAR_ICON, "No date")}</ComboboxItem>
                        <ComboboxSeparator />
                        {presets.map(option).collect_view()}
                        <ComboboxSeparator />
                        <ComboboxItem value=CUSTOM_DATE>
                            {row(lucide::CALENDAR_SEARCH_ICON, "Custom date...")}
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <Dialog open=picker_open on_open_change=move |next| picker_open.set(next)>
                <DialogContent class="flex w-auto max-w-[calc(100vw-2rem)] flex-col gap-0 overflow-hidden sm:max-w-none">
                    <DialogHeader>
                        <DialogTitle>"Pick a date"</DialogTitle>
                    </DialogHeader>
                    <div class="py-3">
                        <Calendar
                            selected=draft
                            default_month=draft.get_untracked().unwrap_or(today)
                            number_of_months=2_usize
                            paged_navigation=true
                            show_outside_days=false
                        />
                    </div>
                    <DialogFooter>
                        <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>"Dismiss"</DialogClose>
                        <Button size=ButtonSize::Sm on:click=confirm disabled=Signal::derive(move || draft.get().is_none())>
                            "Confirm"
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </Field>
    }
}

fn presets(today: Date) -> [Preset; 5] {
    // On the last day of a week or a month, the next one is proposed.
    let week_end = today.end_of_week(1);
    let week_end = if today == week_end { week_end.add_days(7) } else { week_end };
    let month_end = today.end_of_month();
    let month_end = if today == month_end { today.add_months(1).end_of_month() } else { month_end };
    [
        Preset { id: "tomorrow", label: "Tomorrow", date: today.add_days(1) },
        Preset { id: "end-of-week", label: "End of week", date: week_end },
        Preset { id: "in-one-week", label: "In one week", date: today.add_days(7) },
        Preset { id: "end-of-month", label: "End of month", date: month_end },
        Preset { id: "in-one-month", label: "In one month", date: today.add_months(1) },
    ]
}

fn row(icon: IconData, label: impl Into<String>) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Icon icon=icon class="size-4 shrink-0 text-muted-foreground" />
            <span class="truncate">{label.into()}</span>
        </span>
    }
}
