use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup33() -> impl IntoView {
    let env = RwSignal::new(Some("development".to_string()));
    let range = RwSignal::new(Some("12h".to_string()));
    view! {
        <ButtonGroup>
            <Select value=Signal::derive(move || env.get().unwrap_or_default()) on_value_change=move |next: String| env.set(Some(next).filter(|v| !v.is_empty())) items=[("production", "Production"), ("staging", "Staging"), ("development", "Development")]>
                <SelectTrigger class="w-40">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "production" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                    <span>"Production"</span>
                                </span>
                            }.into_any(),
                            "staging" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::LAYERS_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                    <span>"Staging"</span>
                                </span>
                            }.into_any(),
                            "development" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::TERMINAL_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                    <span>"Development"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="flex items-center gap-2">
                                    <span />
                                </span>
                            }.into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false align=Align::Start>
                    <SelectGroup>
                        <SelectItem value="production">
                            <div class="flex items-center gap-2">
                                <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                <span>"Production"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="staging">
                            <div class="flex items-center gap-2">
                                <Icon icon=lucide::LAYERS_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                <span>"Staging"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="development">
                            <div class="flex items-center gap-2">
                                <Icon icon=lucide::TERMINAL_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                <span>"Development"</span>
                            </div>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Select value=Signal::derive(move || range.get().unwrap_or_default()) on_value_change=move |next: String| range.set(Some(next).filter(|v| !v.is_empty())) items=[("1h", "Last hour"), ("6h", "Last 6 hours"), ("12h", "Last 12 hours"), ("24h", "Last 24 hours"), ("3d", "Last 3 days"), ("7d", "Last 7 days"), ("14d", "Last 14 days"), ("30d", "Last 30 days")]>
                <SelectTrigger class="w-40">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last hour"</span>
                                </span>
                            }.into_any(),
                            "6h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 6 hours"</span>
                                </span>
                            }.into_any(),
                            "12h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 12 hours"</span>
                                </span>
                            }.into_any(),
                            "24h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 24 hours"</span>
                                </span>
                            }.into_any(),
                            "3d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 3 days"</span>
                                </span>
                            }.into_any(),
                            "7d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 7 days"</span>
                                </span>
                            }.into_any(),
                            "14d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 14 days"</span>
                                </span>
                            }.into_any(),
                            "30d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 30 days"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span />
                                </span>
                            }.into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1h">"Last hour"</SelectItem>
                        <SelectItem value="6h">"Last 6 hours"</SelectItem>
                        <SelectItem value="12h">"Last 12 hours"</SelectItem>
                        <SelectItem value="24h">"Last 24 hours"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Observability Plus"</SelectLabel>
                        <SelectItem value="3d">"Last 3 days"</SelectItem>
                        <SelectItem value="7d">"Last 7 days"</SelectItem>
                        <SelectItem value="14d">"Last 14 days"</SelectItem>
                        <SelectItem value="30d">"Last 30 days"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </ButtonGroup>
    }
}
