use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox3() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <FieldLabel html_for="combobox-framework-invalid">"Framework"</FieldLabel>
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput id="combobox-framework-invalid" attr:placeholder="Select a framework" attr:aria-invalid="true" />
                <ComboboxContent>
                    <ComboboxEmpty>"No items found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
                        <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
                        <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
                        <ComboboxItem value="Remix">"Remix"</ComboboxItem>
                        <ComboboxItem value="Astro">"Astro"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <FieldError errors=vec!["This field is required.".to_string()] />
        </Field>
    }
}
