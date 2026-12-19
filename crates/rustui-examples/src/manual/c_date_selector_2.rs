use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CDateSelector2() -> impl IntoView {
    let value = RwSignal::new(None::<DateSelectorValue>);
    let draft = RwSignal::new(None::<DateSelectorValue>);
    let open = RwSignal::new(false);
    // Each opening starts again from the applied value.
    Effect::new(move || {
        if open.get() {
            draft.set(value.get());
        }
    });
    let text = move || {
        let text = value.get().map(|value| format_date_value(&value, &DEFAULT_DATE_SELECTOR_I18N, "MM/dd/yyyy"));
        text.filter(|text| !text.is_empty()).unwrap_or_else(|| "Select a date".to_string())
    };
    let apply = move |_| {
        value.set(draft.get_untracked());
        open.set(false);
    };
    view! {
        <Popover open=open on_open_change=move |next| open.set(next)>
            <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-56 justify-start")>
                <Icon icon=lucide::CALENDAR_ICON />
                {text}
            </PopoverTrigger>
            <PopoverContent class="w-auto gap-3 p-0" align=Align::Start side_offset=4.0>
                <div class="p-3">
                    <DateSelector
                        value=draft
                        on_change=move |next| draft.set(Some(next))
                        label="Due date"
                        input_hint="Try: 2025, Q4, 05/10/2025"
                    />
                </div>
                <Separator class="p-0" />
                <div class="flex justify-end gap-2 p-3 pt-0">
                    <Button variant=ButtonVariant::Outline on:click=move |_| open.set(false)>
                        "Cancel"
                    </Button>
                    <Button on:click=apply>"Apply"</Button>
                </div>
            </PopoverContent>
        </Popover>
    }
}
