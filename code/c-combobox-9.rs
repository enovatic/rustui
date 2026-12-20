use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCombobox9() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput attr:placeholder="Select a framework">
                    <InputGroupAddon>
                        <Icon icon=lucide::GLOBE_ICON class="text-muted-foreground size-4" />
                    </InputGroupAddon>
                </ComboboxInput>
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
