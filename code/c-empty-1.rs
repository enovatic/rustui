use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty>
                <EmptyHeader>
                    <EmptyTitle>"No projects yet"</EmptyTitle>
                    <EmptyDescription>
                        "You haven't created any projects yet. Get started by creating your first project."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <div class="flex gap-2">
                        <Button render=As::a().attr("href", "#")>"Create project"</Button>
                        <Button variant=ButtonVariant::Outline>"Import project"</Button>
                    </div>
                    <Button variant=ButtonVariant::Link render=As::a().attr("href", "#") class="text-muted-foreground">
                        "Learn more"
                        {" "}
                        <Icon icon=lucide::ARROW_UP_RIGHT_ICON />
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
