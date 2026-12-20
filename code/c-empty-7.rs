use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-16">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::INBOX_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Inbox zero"</EmptyTitle>
                    <EmptyDescription>"You're all caught up. No new messages."</EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}
