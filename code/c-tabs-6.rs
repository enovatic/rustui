use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTabs6() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            <Tabs default_value="overview">
                <TabsList class="w-full">
                    <TabsTrigger value="overview">
                        <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="size-4" />
                        "Overview"
                    </TabsTrigger>
                    <TabsTrigger value="analytics">
                        <Icon icon=lucide::BAR_CHART3_ICON class="size-4" />
                        "Analytics"
                    </TabsTrigger>
                    <TabsTrigger value="settings">
                        <Icon icon=lucide::SETTINGS_ICON class="size-4" />
                        "Settings"
                    </TabsTrigger>
                </TabsList>
                <TabsContent value="overview">
                    <Card>
                        <CardContent>"Overview dashboard content goes here."</CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="analytics">
                    <Card>
                        <CardContent>"Analytics charts and metrics."</CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="settings">
                    <Card>
                        <CardContent>"Application settings and preferences."</CardContent>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    }
}
