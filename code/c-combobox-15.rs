use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox15() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true auto_highlight=true items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_values=["Next.js", "SvelteKit"]>
                <ComboboxChips anchor=anchor>
                    <ComboboxValue each=|value: String| view! {
                            <ComboboxChip show_remove=false>{value}</ComboboxChip>
                        } />
                    <ComboboxChipsInput attr:placeholder="Select frameworks..." />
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
        </Field>
    }
}
