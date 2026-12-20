use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy)]
struct PickerLocale {
    lang: &'static str,
    name: &'static str,
    dir: &'static str,
    hour_cycle: TimePickerHourCycle,
    period_position: TimePickerPeriodPosition,
    labels: TimePickerLabels,
}

const LOCALES: [PickerLocale; 4] = [
    PickerLocale {
        lang: "en",
        name: "English",
        dir: "ltr",
        hour_cycle: TimePickerHourCycle::H12,
        period_position: TimePickerPeriodPosition::End,
        labels: DEFAULT_TIME_PICKER_LABELS,
    },
    PickerLocale {
        lang: "de",
        name: "Deutsch",
        dir: "ltr",
        // A 24-hour clock has no period column, so `period`, `am` and `pm` are left out.
        hour_cycle: TimePickerHourCycle::H24,
        period_position: TimePickerPeriodPosition::End,
        labels: TimePickerLabels {
            placeholder: "Uhrzeit wählen",
            hour: "Stunde",
            minute: "Minute",
            second: "Sekunde",
            now: "Jetzt",
            clear: "Löschen",
            confirm: "OK",
            panel: "Uhrzeit wählen",
            open_picker: "Zeitauswahl öffnen",
            ..DEFAULT_TIME_PICKER_LABELS
        },
    },
    PickerLocale {
        lang: "zh",
        name: "中文",
        dir: "ltr",
        hour_cycle: TimePickerHourCycle::H12,
        // 上午 and 下午 come before the time, so the period column leads.
        period_position: TimePickerPeriodPosition::Start,
        labels: TimePickerLabels {
            placeholder: "选择时间",
            hour: "时",
            minute: "分",
            second: "秒",
            period: "上午/下午",
            am: "上午",
            pm: "下午",
            now: "现在",
            clear: "清除",
            confirm: "确定",
            panel: "选择时间",
            open_picker: "打开时间选择器",
            ..DEFAULT_TIME_PICKER_LABELS
        },
    },
    PickerLocale {
        lang: "ar",
        name: "العربية",
        dir: "rtl",
        hour_cycle: TimePickerHourCycle::H12,
        period_position: TimePickerPeriodPosition::End,
        labels: TimePickerLabels {
            placeholder: "اختر الوقت",
            hour: "الساعة",
            minute: "الدقيقة",
            second: "الثانية",
            period: "ص/م",
            am: "ص",
            pm: "م",
            now: "الآن",
            clear: "مسح",
            confirm: "تم",
            panel: "اختر الوقت",
            open_picker: "فتح منتقي الوقت",
            format_segment: arabic_digits,
            ..DEFAULT_TIME_PICKER_LABELS
        },
    },
];

/// Column typeahead accepts both digit sets.
fn arabic_digits(value: u32, _: TimePickerUnit) -> String {
    let arabic = |digit: char| digit.to_digit(10).and_then(|digit| char::from_u32(0x660 + digit)).unwrap_or(digit);
    format!("{value:02}").chars().map(arabic).collect()
}

#[component]
pub fn CTimePicker11() -> impl IntoView {
    // One value for every tab: the language changes the labels and the clock, never the stored `HH:mm`.
    let value = RwSignal::new(Some("14:30".to_string()));
    let status = move || match value.get() {
        Some(value) => format!("Stored as {value} in every language"),
        None => "No time stored".to_string(),
    };
    // Each tab names its language in that language; `lang` lets a screen reader pronounce it.
    let tab = |locale: PickerLocale| {
        view! {
            <TabsTrigger value=locale.lang attr:lang=locale.lang>
                {locale.name}
            </TabsTrigger>
        }
    };
    let panel = move |locale: PickerLocale| {
        view! {
            <TabsContent value=locale.lang>
                // Arabic mirrors the header and footer; the columns keep hour first.
                <div dir=locale.dir lang=locale.lang>
                    <Card class="w-fit py-0">
                        <TimePicker
                            value=value
                            on_value_change=move |next| value.set(next)
                            hour_cycle=locale.hour_cycle
                            period_position=locale.period_position
                            labels=locale.labels
                        >
                            <TimePickerPanel />
                        </TimePicker>
                    </Card>
                </div>
            </TabsContent>
        }
    };
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-3">
            <Tabs default_value="en">
                <TabsList>{LOCALES.into_iter().map(tab).collect_view()}</TabsList>
                {LOCALES.into_iter().map(panel).collect_view()}
            </Tabs>
            <p role="status" class="text-muted-foreground text-sm">
                {status}
            </p>
        </div>
    }
}
