use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["monthly"] variant=ToggleVariant::Outline size=ToggleSize::Lg>
                <ToggleGroupItem value="monthly">"Monthly"</ToggleGroupItem>
                <ToggleGroupItem value="yearly" class="gap-2">
                    "Yearly"
                    <span class="bg-primary text-primary-foreground rounded-full px-2 py-0.5 text-xs font-medium">
                        "Save 20%"
                    </span>
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
