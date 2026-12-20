use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup17() -> impl IntoView {
    let value = RwSignal::new("".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupTextarea attr:placeholder="Description..." prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:maxlength="140" class="min-h-16 pb-12">
                    {move || value.get()}
                </InputGroupTextarea>
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                    <InputGroupText class="text-muted-foreground text-xs">
                        {move || (value.get().encode_utf16().count() as i32).to_string()}
                        "/"
                        {"140"}
                        {" characters"}
                    </InputGroupText>
                    <Icon icon=lucide::INFO_ICON class="text-muted-foreground ml-auto" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
