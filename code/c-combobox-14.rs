use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox14() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <FieldLabel html_for="combobox-multiple-invalid">"Frameworks"</FieldLabel>
            <Combobox multiple=true auto_highlight=true items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_values=["Next.js", "SvelteKit"]>
                <ComboboxChips anchor=anchor>
                    <ComboboxValue each=|value: String| view! {
                            <ComboboxChip show_remove=true>{value}</ComboboxChip>
                        } />
                    <ComboboxChipsInput id="combobox-multiple-invalid" attr:placeholder="Select frameworks..." attr:aria-invalid="true" />
                </ComboboxChips>
                <ComboboxContent anchor=anchor>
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
