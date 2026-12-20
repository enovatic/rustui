use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSelect21() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    view! {
        <Field class="max-w-xs">
            <Select value=Signal::derive(move || value.get().unwrap_or_default()) on_value_change=move |next: String| value.set(Some(next).filter(|v| !v.is_empty())) items=[("", "Select framework"), ("next", "Next.js"), ("svelte", "SvelteKit"), ("nuxt", "Nuxt.js"), ("remix", "Remix"), ("astro", "Astro")]>
                <SelectTrigger class=Signal::derive(move || cn!(if value.get().is_some() { "[&>svg:last-child]:hidden!" } else { "" }))>
                    <SelectValue />
                    {move || (value.get().is_some()).then(|| view! {
                            <div role="button" on:click=move |ev| {
                                    ev.stop_propagation();
                                    value.set(None);
                                } class="text-muted-foreground hover:text-foreground flex size-4 items-center justify-center rounded-sm opacity-70 transition-opacity hover:opacity-100 focus:outline-none">
                                <Icon icon=lucide::XICON class="size-4" />
                                <span class="sr-only">"Clear selection"</span>
                            </div>
                    })}
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectItem value="next">"Next.js"</SelectItem>
                    <SelectItem value="svelte">"SvelteKit"</SelectItem>
                    <SelectItem value="nuxt">"Nuxt.js"</SelectItem>
                    <SelectItem value="remix">"Remix"</SelectItem>
                    <SelectItem value="astro">"Astro"</SelectItem>
                </SelectContent>
            </Select>
        </Field>
    }
}
