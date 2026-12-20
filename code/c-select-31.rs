use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect31() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="sans" items=[("sans", "Inter"), ("mono", "Mono"), ("serif", "Serif")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "sans" => view! {
                                <span class="font-sans">"Inter"</span>
                            }.into_any(),
                            "mono" => view! {
                                <span class="font-mono">"Mono"</span>
                            }.into_any(),
                            "serif" => view! {
                                <span class="font-serif">"Serif"</span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="sans">
                            <span class="font-sans">"Inter"</span>
                        </SelectItem>
                        <SelectItem value="mono">
                            <span class="font-mono">"Mono"</span>
                        </SelectItem>
                        <SelectItem value="serif">
                            <span class="font-serif">"Serif"</span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
