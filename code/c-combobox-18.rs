use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCombobox18() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    view! {
        <Field class="max-w-xs">
            <Combobox value=Signal::derive(move || value.get().unwrap_or_default()) on_value_change=move |next: String| value.set(Some(next).filter(|v| !v.is_empty())) items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput attr:placeholder="Select framework" show_trigger=false show_clear=true>
                    {move || (!value.get().is_some()).then(|| view! {
                            <ComboboxTrigger icon=|| view! {
                                    <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="text-muted-foreground pointer-events-none size-4" />
                                } />
                    })}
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
