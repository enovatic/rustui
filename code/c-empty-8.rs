use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Card class="w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Team Members"</CardTitle>
                    <CardDescription>"Manage your team and their permissions."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant=EmptyMediaVariant::Icon>
                                <Icon icon=lucide::USERS_ICON />
                            </EmptyMedia>
                            <EmptyTitle>"No team members"</EmptyTitle>
                            <EmptyDescription>
                                "Invite people to collaborate on this project."
                            </EmptyDescription>
                        </EmptyHeader>
                        <EmptyContent>
                            <Button size=ButtonSize::Sm>
                                <Icon icon=lucide::USER_PLUS_ICON attr:data-icon="inline-start" />
                                "Invite People"
                            </Button>
                        </EmptyContent>
                    </Empty>
                </CardContent>
            </Card>
        </div>
    }
}
