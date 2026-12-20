use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_value="Next.js">
                <ComboboxInput attr:placeholder="Select a framework" show_clear=true />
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
        </Field>
    }
}
