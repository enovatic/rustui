use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTabs8() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-6">
            <Tabs default_value="projects" orientation=Orientation::Vertical class="gap-5">
                <TabsList variant=TabsListVariant::Line class="w-48 shrink-0">
                    <TabsTrigger value="projects" class="justify-start gap-2">
                        <Icon icon=lucide::FOLDER_ICON class="size-4" />
                        "Projects"
                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm class="ml-auto">"8"</Badge>
                    </TabsTrigger>
                    <TabsTrigger value="tasks" class="justify-start gap-2">
                        <Icon icon=lucide::CHECK_SQUARE_ICON class="size-4" />
                        "Tasks"
                        <Badge variant=BadgeVariant::PrimaryLight size=BadgeSize::Sm class="ml-auto">
                            "24"
                        </Badge>
                    </TabsTrigger>
                    <TabsTrigger value="team" class="justify-start gap-2">
                        <Icon icon=lucide::USERS_ICON class="size-4" />
                        "Team"
                    </TabsTrigger>
                    <TabsTrigger value="reports" class="justify-start gap-2">
                        <Icon icon=lucide::FILE_TEXT_ICON class="size-4" />
                        "Reports"
                    </TabsTrigger>
                </TabsList>
                <TabsContent value="projects">
                    <Card>
                        <CardContent>
                            <h3 class="text-foreground mb-2 font-semibold">"Active Projects"</h3>
                            <p>"8 projects are currently in progress across your workspace."</p>
                        </CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="tasks">
                    <Card>
                        <CardContent>
                            <h3 class="text-foreground mb-2 font-semibold">"Pending Tasks"</h3>
                            <p>"24 tasks need your attention this week."</p>
                        </CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="team">
                    <Card>
                        <CardContent>
                            <h3 class="text-foreground mb-2 font-semibold">"Team Members"</h3>
                            <p>"Manage your team and their access permissions."</p>
                        </CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="reports">
                    <Card>
                        <CardContent>
                            <h3 class="text-foreground mb-2 font-semibold">"Reports"</h3>
                            <p>"View generated reports and export data."</p>
                        </CardContent>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    }
}
