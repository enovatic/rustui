use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSelect22() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    view! {
        <Field class="max-w-xs">
            <Select value=Signal::derive(move || value.get().unwrap_or_default()) on_value_change=move |next: String| value.set(Some(next).filter(|v| !v.is_empty())) items=[("", "Select an option"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple"), ("strawberry", "Strawberry")]>
                <SelectTrigger class="w-[200px] [&>svg:last-child]:hidden!">
                    <SelectValue />
                    {move || if value.get().is_some() { view! {
                                <div role="button" on:click=move |ev| {
                                        ev.stop_propagation();
                                        value.set(None);
                                    } class="text-muted-foreground hover:text-foreground flex size-4 items-center justify-center rounded-sm opacity-70 transition-opacity hover:opacity-100 focus:outline-none">
                                    <Icon icon=lucide::XICON class="size-4" />
                                    <span class="sr-only">"Clear selection"</span>
                                </div>
                        }.into_any() } else { view! {
                                <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="text-muted-foreground size-4" />
                    }.into_any() }}
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                        <SelectItem value="strawberry">"Strawberry"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
