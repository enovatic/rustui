use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="min-h-[300px] w-full max-w-md">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Spinner class="size-4" />
                    </EmptyMedia>
                    <EmptyTitle>"Loading projects"</EmptyTitle>
                    <EmptyDescription>
                        "Please wait while we fetch your project data. This should only take a moment."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline disabled=true>"Cancel"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
