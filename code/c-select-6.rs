use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect6() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("Starter", "Starter"), ("Professional", "Professional"), ("Enterprise", "Enterprise")] default_value="Starter">
                <SelectTrigger class="h-auto! w-full">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "Starter" => view! {
                                <Item size=ItemSize::Xs class="w-full p-0">
                                    <ItemContent class="gap-0">
                                        <ItemTitle>"Starter"</ItemTitle>
                                        <ItemDescription class="text-xs">
                                            "Perfect for individuals getting started."
                                        </ItemDescription>
                                    </ItemContent>
                                </Item>
                            }.into_any(),
                            "Professional" => view! {
                                <Item size=ItemSize::Xs class="w-full p-0">
                                    <ItemContent class="gap-0">
                                        <ItemTitle>"Professional"</ItemTitle>
                                        <ItemDescription class="text-xs">
                                            "Ideal for growing teams and businesses."
                                        </ItemDescription>
                                    </ItemContent>
                                </Item>
                            }.into_any(),
                            "Enterprise" => view! {
                                <Item size=ItemSize::Xs class="w-full p-0">
                                    <ItemContent class="gap-0">
                                        <ItemTitle>"Enterprise"</ItemTitle>
                                        <ItemDescription class="text-xs">
                                            "Advanced features for large organizations."
                                        </ItemDescription>
                                    </ItemContent>
                                </Item>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="Starter">
                            <Item size=ItemSize::Xs class="w-full p-0">
                                <ItemContent class="gap-0">
                                    <ItemTitle>"Starter"</ItemTitle>
                                    <ItemDescription class="text-xs">
                                        "Perfect for individuals getting started."
                                    </ItemDescription>
                                </ItemContent>
                            </Item>
                        </SelectItem>
                        <SelectItem value="Professional">
                            <Item size=ItemSize::Xs class="w-full p-0">
                                <ItemContent class="gap-0">
                                    <ItemTitle>"Professional"</ItemTitle>
                                    <ItemDescription class="text-xs">
                                        "Ideal for growing teams and businesses."
                                    </ItemDescription>
                                </ItemContent>
                            </Item>
                        </SelectItem>
                        <SelectItem value="Enterprise">
                            <Item size=ItemSize::Xs class="w-full p-0">
                                <ItemContent class="gap-0">
                                    <ItemTitle>"Enterprise"</ItemTitle>
                                    <ItemDescription class="text-xs">
                                        "Advanced features for large organizations."
                                    </ItemDescription>
                                </ItemContent>
                            </Item>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
