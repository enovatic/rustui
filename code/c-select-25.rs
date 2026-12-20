use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect25() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="us" items=[("us", "United States"), ("gb", "United Kingdom"), ("de", "Germany"), ("fr", "France"), ("jp", "Japan"), ("au", "Australia")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "us" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇺🇸"</span>
                                    <span>"United States"</span>
                                </span>
                            }.into_any(),
                            "gb" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇬🇧"</span>
                                    <span>"United Kingdom"</span>
                                </span>
                            }.into_any(),
                            "de" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇩🇪"</span>
                                    <span>"Germany"</span>
                                </span>
                            }.into_any(),
                            "fr" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇫🇷"</span>
                                    <span>"France"</span>
                                </span>
                            }.into_any(),
                            "jp" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇯🇵"</span>
                                    <span>"Japan"</span>
                                </span>
                            }.into_any(),
                            "au" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇦🇺"</span>
                                    <span>"Australia"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="us">
                            <span class="flex items-center gap-2">
                                <span>"🇺🇸"</span>
                                <span>"United States"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="gb">
                            <span class="flex items-center gap-2">
                                <span>"🇬🇧"</span>
                                <span>"United Kingdom"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="de">
                            <span class="flex items-center gap-2">
                                <span>"🇩🇪"</span>
                                <span>"Germany"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="fr">
                            <span class="flex items-center gap-2">
                                <span>"🇫🇷"</span>
                                <span>"France"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="jp">
                            <span class="flex items-center gap-2">
                                <span>"🇯🇵"</span>
                                <span>"Japan"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="au">
                            <span class="flex items-center gap-2">
                                <span>"🇦🇺"</span>
                                <span>"Australia"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
