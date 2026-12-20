use leptos::prelude::*;
use rustui::*;

fn dropdown(list: CalendarDropdown) -> AnyView {
    view! {
        <Select value=list.value on_value_change=list.on_change>
            <SelectTrigger>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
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
pub fn CCalendar9() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    let classes = CalendarClasses {
        nav: Some(
            "flex items-center w-full absolute top-0 inset-x-0 justify-between pointer-events-none [&>button]:pointer-events-auto",
        ),
        dropdowns: Some("flex w-full items-center justify-center gap-3 [&>span]:text-sm [&>span]:font-medium"),
        ..Default::default()
    };
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar
                    selected=date
                    caption_layout=CalendarCaption::DropdownYears
                    start_month=Date::new(1980, 7, 1)
                    classes=classes
                    dropdown=dropdown
                />
            </CardContent>
        </Card>
    }
}
