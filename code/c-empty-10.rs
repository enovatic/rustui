use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="border py-12">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::BAR_CHART3_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"No data yet"</EmptyTitle>
                    <EmptyDescription>
                        "Once your project starts receiving traffic, analytics will appear here."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <div class="flex gap-2">
                        <Button size=ButtonSize::Sm>"Connect Data Source"</Button>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"View Docs"</Button>
                    </div>
                </EmptyContent>
            </Empty>
        </div>
    }
}
