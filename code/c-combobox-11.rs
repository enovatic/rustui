use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

#[component]
pub fn CCombobox11() -> impl IntoView {
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let form = event_target(&ev);
        let Ok(data) = FormData::new_with_form(&form) else { return };
        let framework = data.get("framework").as_string().unwrap_or_default();
        toast(format!("You selected {framework} as your framework.")).show();
    };
    let item = |item: &'static str| view! { <ComboboxItem value=item>{item}</ComboboxItem> };
    view! {
        <form id="form-with-combobox" on:submit=on_submit class="w-full max-w-xs space-y-4">
            <Field>
                <FieldLabel html_for="framework">"Framework"</FieldLabel>
                <Combobox items=FRAMEWORKS>
                    <ComboboxInput
                        id="framework"
                        attr:name="framework"
                        attr:placeholder="Select a framework"
                        attr:required=""
                    />
                    <ComboboxContent>
                        <ComboboxEmpty>"No items found."</ComboboxEmpty>
                        <ComboboxList>{FRAMEWORKS.map(item).collect_view()}</ComboboxList>
                    </ComboboxContent>
                </Combobox>
            </Field>
            <Button r#type="submit" attr:form="form-with-combobox" class="w-full">
                "Submit"
            </Button>
        </form>
    }
}
