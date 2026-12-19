use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CDateSelector3() -> impl IntoView {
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
        if let Some(chosen) = draft.get_untracked() {
            value.set(Some(chosen));
        }
        open.set(false);
    };
    view! {
        <Dialog open=open on_open_change=move |next| open.set(next)>
            <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-56 justify-start")>
                <Icon icon=lucide::CALENDAR_ICON />
                {text}
            </DialogTrigger>
            <DialogContent class="sm:max-w-lg" show_close_button=false>
                <DialogHeader>
                    <DialogTitle>"Select Due Date"</DialogTitle>
                </DialogHeader>
                <DateSelector value=draft on_change=move |next| draft.set(Some(next)) />
                <DialogFooter>
                    <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Cancel"</DialogClose>
                    <Button on:click=apply>"Apply"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
