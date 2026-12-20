use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect27() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="startup" items=[("startup", "Startup"), ("business", "Business"), ("enterprise", "Enterprise")]>
                <SelectTrigger class="w-[240px] [&_span.text-muted-foreground]:hidden">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "startup" => "Startup",
                            "business" => "Business",
                            "enterprise" => "Enterprise",
                            _ => "",
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="startup" class="[&_svg]:text-primary">
                            <div class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Startup"</span>
                                <span class="text-muted-foreground text-xs">"For small teams up to 10"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="business" class="[&_svg]:text-primary">
                            <div class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Business"</span>
                                <span class="text-muted-foreground text-xs">"For growing companies"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="enterprise" class="[&_svg]:text-primary">
                            <div class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Enterprise"</span>
                                <span class="text-muted-foreground text-xs">"Unlimited everything"</span>
                            </div>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
