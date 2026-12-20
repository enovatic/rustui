use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Card class="w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Tasks"</CardTitle>
                    <CardDescription>"Track and manage your to-dos."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant=EmptyMediaVariant::Icon>
                                <Icon icon=lucide::CIRCLE_CHECK_ICON />
                            </EmptyMedia>
                            <EmptyTitle>"All clear"</EmptyTitle>
                            <EmptyDescription>
                                "You have no pending tasks. Enjoy the downtime or create a new one."
                            </EmptyDescription>
                        </EmptyHeader>
                        <EmptyContent>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>
                                <Icon icon=lucide::PLUS_ICON attr:data-icon="inline-start" />
                                "New Task"
                            </Button>
                        </EmptyContent>
                    </Empty>
                </CardContent>
            </Card>
        </div>
    }
}
