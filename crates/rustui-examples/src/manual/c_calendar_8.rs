use leptos::prelude::*;
use rustui::*;

fn dropdown(list: CalendarDropdown) -> AnyView {
    view! {
        <Select value=list.value on_value_change=list.on_change>
            <SelectTrigger class="first:grow">
                <SelectValue view=move |_: Values| list.current() />
            </SelectTrigger>
            <SelectContent align=Align::Start>
                <For each=move || list.options.get() key=|option| option.value.clone() let:option>
                    <SelectItem value=option.value disabled=option.disabled>
                        {option.label}
                    </SelectItem>
                </For>
            </SelectContent>
        </Select>
    }
    .into_any()
}

#[component]
pub fn CCalendar8() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    let classes = CalendarClasses {
        month_caption: Some("mx-0"),
        dropdowns: Some("flex w-full items-center gap-2"),
        ..Default::default()
    };
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar
                    selected=date
                    caption_layout=CalendarCaption::Dropdown
                    start_month=Date::new(1980, 7, 1)
                    hide_navigation=true
                    classes=classes
                    dropdown=dropdown
                />
            </CardContent>
        </Card>
    }
}
