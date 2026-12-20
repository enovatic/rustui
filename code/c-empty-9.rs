use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="bg-muted py-16">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::BELL_OFF_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"No notifications"</EmptyTitle>
                    <EmptyDescription>"When you get notifications, they'll show up here."</EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}
