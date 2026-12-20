use leptos::prelude::*;
use rustui::date::{DateLocale, TimeZone, locale, use_today};
use rustui::icons::lucide;
use rustui::*;

// ------------------------------------------------------------------ data

/// Task tree. The Launch rows and "Release prep" start empty: click or drag on them to schedule the task.
fn tasks() -> Vec<GanttResource> {
    let row = GanttResource::new;
    vec![
        GanttResource::group("planning", "Planning", [row("brief", "Project brief"), row("scope", "Scope review")]),
        GanttResource::group(
            "design",
            "Design",
            [row("wireframes", "Wireframes"), row("visual-design", "Visual design")],
        ),
        GanttResource::group(
            "build",
            "Build",
            [
                row("frontend", "Frontend"),
                row("backend", "Backend"),
                row("qa", "QA pass"),
                row("release-prep", "Release prep"),
            ],
        ),
        GanttResource::group(
            "launch",
            "Launch",
            [row("docs", "Docs"), row("marketing-site", "Marketing site"), row("announcement", "Announcement")],
        ),
    ]
}

/// Bars around the current week. `start` counts days from its Sunday.
fn bars(today: Date) -> Vec<ScheduleEvent> {
    let week = today.start_of_week(0);
    let day = |offset: i64| TimeZone::LOCAL.midnight(week.add_days(offset));
    let bar = |row: &str, title: &str, start: i64, days: i64, color: &str, progress: Option<f64>| ScheduleEvent {
        all_day: true,
        color: Some(format!("var(--color-{color}-500)")),
        resource_id: Some(row.to_string()),
        progress,
        ..ScheduleEvent::new(format!("bar-{row}"), title, day(start), day(start + days))
    };
    vec![
        bar("brief", "Project brief", -9, 3, "blue", Some(100.0)),
        bar("scope", "Scope review", -6, 2, "sky", Some(100.0)),
        bar("wireframes", "Wireframes", -4, 4, "violet", Some(80.0)),
        bar("visual-design", "Visual design", 0, 5, "purple", Some(35.0)),
        bar("frontend", "Frontend", 3, 7, "emerald", Some(10.0)),
        bar("backend", "Backend", 5, 6, "teal", None),
        bar("qa", "QA pass", 12, 4, "amber", None),
    ]
}

// ------------------------------------------------------------------ languages and time zones

const LANGUAGES: [(&str, &str); 6] =
    [("en", "English"), ("de", "Deutsch"), ("fr", "Français"), ("es", "Español"), ("ja", "日本語"), ("ar", "العربية")];

/// Dates of the language, and the labels it doesn't cover. It also gives the first day of the week.
fn language(id: &str) -> (&'static DateLocale, GanttLabels) {
    let labels = |today, schedule_hint, reorder, scales| GanttLabels {
        today,
        schedule_hint,
        reorder,
        scales,
        ..GanttLabels::default()
    };
    match id {
        "de" => (
            &locale::DE,
            labels("Heute", "Zum Planen klicken", "Neu anordnen", ["Tag", "Woche", "Monat", "Quartal", "Jahr"]),
        ),
        "fr" => (
            &locale::FR,
            labels(
                "Aujourd'hui",
                "Cliquer pour planifier",
                "Réorganiser",
                ["Jour", "Semaine", "Mois", "Trimestre", "Année"],
            ),
        ),
        "es" => (
            &locale::ES,
            labels("Hoy", "Clic para programar", "Reordenar", ["Día", "Semana", "Mes", "Trimestre", "Año"]),
        ),
        "ja" => (&locale::JA, labels("今日", "クリックして予定を追加", "並べ替え", ["日", "週", "月", "四半期", "年"])),
        "ar" => {
            (&locale::AR, labels("اليوم", "انقر لإضافة جدول", "إعادة ترتيب", ["يوم", "أسبوع", "شهر", "ربع سنوي", "سنة"]))
        }
        _ => (&locale::EN_US, GanttLabels::default()),
    }
}

/// Each option gives its id, its label and the name of its zone.
const TIME_ZONES: [(&str, &str, Option<&str>); 5] = [
    ("local", "Browser", None),
    ("ny", "New York", Some("America/New_York")),
    ("london", "London", Some("Europe/London")),
    ("tokyo", "Tokyo", Some("Asia/Tokyo")),
    ("kolkata", "Kolkata", Some("Asia/Kolkata")),
];

fn time_zone(id: &str) -> TimeZone {
    let name = TIME_ZONES.iter().find(|(zone, ..)| *zone == id).and_then(|(.., name)| *name);
    name.and_then(TimeZone::named).unwrap_or(TimeZone::LOCAL)
}

// ------------------------------------------------------------------ settings

#[derive(Clone, PartialEq)]
struct Settings {
    row_checkboxes: bool,
    summary_bars: bool,
    zoom_control: bool,
    offscreen_indicators: bool,
    infinite_scroll: bool,
    now_indicator: bool,
    off_days: bool,
    drag_create: bool,
    schedule_hint: bool,
    bar_label: String,
    lines: String,
    interactions: ScheduleInteractions,
    language: String,
    time_zone: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            row_checkboxes: true,
            summary_bars: true,
            zoom_control: true,
            offscreen_indicators: true,
            infinite_scroll: true,
            now_indicator: true,
            off_days: false,
            drag_create: true,
            schedule_hint: true,
            bar_label: "inside".to_string(),
            lines: "vertical".to_string(),
            interactions: ScheduleInteractions::default(),
            language: "en".to_string(),
            time_zone: "local".to_string(),
        }
    }
}

/// Points to one setting, to read it or to change it.
type Field<T> = fn(&mut Settings) -> &mut T;

#[component]
fn SettingSwitch(
    settings: RwSignal<Settings>,
    #[prop(into)] id: String,
    label: &'static str,
    field: Field<bool>,
) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between gap-4 py-1">
            <Label html_for=id.clone() class="font-normal">
                {label}
            </Label>
            <Switch
                id=id
                checked=Signal::derive(move || *field(&mut settings.get()))
                on_checked_change=move |checked| settings.update(|settings| *field(settings) = checked)
            />
        </div>
    }
}

#[component]
fn SettingRadio(
    settings: RwSignal<Settings>,
    id: &'static str,
    label: &'static str,
    options: Vec<(&'static str, &'static str)>,
    field: Field<String>,
) -> impl IntoView {
    let radio = move |(value, label): (&'static str, &'static str)| {
        let id = format!("{id}-{value}");
        view! {
            <div class="flex items-center gap-2 py-0.5">
                <RadioGroupItem value=value id=id.clone() />
                <Label html_for=id class="font-normal">
                    {label}
                </Label>
            </div>
        }
    };
    view! {
        <div class="space-y-1.5">
            <div class="text-muted-foreground text-xs font-medium">{label}</div>
            <RadioGroup
                value=Signal::derive(move || field(&mut settings.get()).clone())
                on_value_change=move |value| settings.update(|settings| *field(settings) = value)
            >
                {options.into_iter().map(radio).collect_view()}
            </RadioGroup>
        </div>
    }
}

#[component]
fn SettingSelect(
    settings: RwSignal<Settings>,
    id: &'static str,
    label: &'static str,
    options: Vec<(&'static str, &'static str)>,
    field: Field<String>,
) -> impl IntoView {
    let choices = options.clone();
    let item = |(value, label): (&'static str, &'static str)| view! { <SelectItem value=value>{label}</SelectItem> };
    view! {
        <div class="flex items-center justify-between gap-4 py-1">
            <Label html_for=id class="font-normal">
                {label}
            </Label>
            // `items` gives the label to show for the current value.
            <Select
                items=options
                value=Signal::derive(move || field(&mut settings.get()).clone())
                on_value_change=move |value| settings.update(|settings| *field(settings) = value)
            >
                <SelectTrigger id=id size=SelectSize::Sm class="w-36">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{choices.iter().copied().map(item).collect_view()}</SelectContent>
            </Select>
        </div>
    }
}

#[component]
fn SettingsMenu(settings: RwSignal<Settings>) -> impl IntoView {
    let zones = || TIME_ZONES.iter().map(|(id, label, _)| (*id, *label)).collect::<Vec<_>>();
    view! {
        <Popover>
            <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                <Icon icon=lucide::SETTINGS_ICON class="size-4" />
                "Settings"
            </PopoverTrigger>
            <PopoverContent align=Align::End class="w-80 p-0">
                // One tab per group of settings, so that the menu never has to scroll.
                <Tabs default_value="display">
                    <div class="border-b p-2">
                        <TabsList class="grid w-full grid-cols-4">
                            <TabsTrigger value="display">"Display"</TabsTrigger>
                            <TabsTrigger value="behavior">"Behavior"</TabsTrigger>
                            <TabsTrigger value="style">"Style"</TabsTrigger>
                            <TabsTrigger value="region">"Region"</TabsTrigger>
                        </TabsList>
                    </div>
                    <TabsContent value="display" class="space-y-0.5 p-3">
                        <SettingSwitch
                            settings=settings
                            id="gantt1-row-checkboxes"
                            label="Row checkboxes"
                            field=|settings| &mut settings.row_checkboxes
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-summary-bars"
                            label="Summary bars"
                            field=|settings| &mut settings.summary_bars
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-zoom-control"
                            label="Zoom control"
                            field=|settings| &mut settings.zoom_control
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-offscreen-chips"
                            label="Off-screen chips"
                            field=|settings| &mut settings.offscreen_indicators
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-infinite-scroll"
                            label="Infinite scroll"
                            field=|settings| &mut settings.infinite_scroll
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-now-indicator"
                            label="Now indicator"
                            field=|settings| &mut settings.now_indicator
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-off-days"
                            label="Mark off days"
                            field=|settings| &mut settings.off_days
                        />
                    </TabsContent>
                    <TabsContent value="behavior" class="space-y-0.5 p-3">
                        <SettingSwitch
                            settings=settings
                            id="gantt1-drag"
                            label="Drag to move"
                            field=|settings| &mut settings.interactions.drag
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-resize"
                            label="Resize"
                            field=|settings| &mut settings.interactions.resize
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-select-slot"
                            label="Select slot"
                            field=|settings| &mut settings.interactions.select_slot
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-drag-create"
                            label="Drag to create"
                            field=|settings| &mut settings.drag_create
                        />
                        <SettingSwitch
                            settings=settings
                            id="gantt1-schedule-hint"
                            label="Schedule hint"
                            field=|settings| &mut settings.schedule_hint
                        />
                    </TabsContent>
                    <TabsContent value="style" class="space-y-4 p-3">
                        <SettingRadio
                            settings=settings
                            id="gantt1-label"
                            label="Bar label"
                            options=vec![("inside", "Inside"), ("outside", "Outside"), ("auto", "Auto")]
                            field=|settings| &mut settings.bar_label
                        />
                        <SettingRadio
                            settings=settings
                            id="gantt1-lines"
                            label="Grid lines"
                            options=vec![("vertical", "Vertical"), ("both", "Both"), ("none", "None")]
                            field=|settings| &mut settings.lines
                        />
                    </TabsContent>
                    <TabsContent value="region" class="space-y-2 p-3">
                        <SettingSelect
                            settings=settings
                            id="gantt1-language"
                            label="Language"
                            options=LANGUAGES.to_vec()
                            field=|settings| &mut settings.language
                        />
                        <SettingSelect
                            settings=settings
                            id="gantt1-timezone"
                            label="Time zone"
                            options=zones()
                            field=|settings| &mut settings.time_zone
                        />
                        <p class="text-muted-foreground text-xs leading-relaxed">
                            "Language switches the date-fns locale, the scale names, and the week start. Time zone re-anchors every bar. Arabic also flips the chart to right-to-left."
                        </p>
                    </TabsContent>
                </Tabs>
                <div class="border-t p-2">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        class="w-full"
                        on:click=move |_| settings.set(Settings::default())
                    >
                        <Icon icon=lucide::ROTATE_CCW_ICON class="size-3.5" />
                        "Reset to defaults"
                    </Button>
                </div>
            </PopoverContent>
        </Popover>
    }
}

// ------------------------------------------------------------------ chart

#[component]
pub fn CGantt1() -> impl IntoView {
    let today = use_today();
    let gantt = GanttApi::new();
    let settings = RwSignal::new(Settings::default());
    let on = move |field: Field<bool>| Signal::derive(move || *field(&mut settings.get()));
    let words = Signal::derive(move || language(&settings.get().language));
    let bar_label = move || match settings.get().bar_label.as_str() {
        "outside" => GanttBarLabel::Outside,
        "auto" => GanttBarLabel::Auto,
        _ => GanttBarLabel::Inside,
    };
    let lines = move || match settings.get().lines.as_str() {
        "both" => GanttLines::BOTH,
        "none" => GanttLines::NONE,
        _ => GanttLines::VERTICAL,
    };

    // A row holds one task: only the empty ones can be scheduled.
    let is_free = move |slot: ScheduleSlot| !gantt.events().iter().any(|event| event.resource_id == slot.resource_id);
    let schedule = move |slot: ScheduleSlot| {
        let Some(id) = slot.resource_id else { return };
        let title = GanttResource::find(&tasks(), &id).map(|task| task.title.clone()).unwrap_or_default();
        gantt.add_event(ScheduleEvent {
            all_day: true,
            color: Some("var(--color-indigo-500)".to_string()),
            resource_id: Some(id.clone()),
            ..ScheduleEvent::new(format!("scheduled-{id}"), title, slot.start, slot.end)
        });
    };
    view! {
        <div class="w-full p-4" dir=move || if settings.get().language == "ar" { "rtl" } else { "ltr" }>
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <Gantt
                        default_events=Signal::derive(move || bars(today.get()))
                        resources=tasks()
                        default_scale=GanttScale::Month
                        api=gantt
                        locale=Signal::derive(move || words.get().0)
                        labels=Signal::derive(move || words.get().1)
                        time_zone=Signal::derive(move || time_zone(&settings.get().time_zone))
                        tree_panel=GanttTreePanel { width: 200.0, ..GanttTreePanel::default() }
                        row_checkboxes=on(|settings| &mut settings.row_checkboxes)
                        summary_bars=on(|settings| &mut settings.summary_bars)
                        zoom_control=on(|settings| &mut settings.zoom_control)
                        offscreen_indicators=on(|settings| &mut settings.offscreen_indicators)
                        infinite_scroll=on(|settings| &mut settings.infinite_scroll)
                        now_indicator=on(|settings| &mut settings.now_indicator)
                        off_days=Signal::derive(move || OffDays::from(settings.get().off_days))
                        drag_create=on(|settings| &mut settings.drag_create)
                        schedule_hint=on(|settings| &mut settings.schedule_hint)
                        bar_label=Signal::derive(bar_label)
                        timeline_lines=Signal::derive(lines)
                        interactions=Signal::derive(move || settings.get().interactions)
                        can_select_slot=is_free
                        on_select_slot=schedule
                        class="h-[520px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 border-b pe-3">
                            <GanttNav class="min-w-0 flex-1 border-b-0" />
                            <GanttToolbar>
                                <SettingsMenu settings=settings />
                            </GanttToolbar>
                        </div>
                        <GanttView />
                    </Gantt>
                </CardContent>
            </Card>
        </div>
    }
}
