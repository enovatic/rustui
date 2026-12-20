use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTabs9() -> impl IntoView {
    let period = RwSignal::new("monthly".to_string());
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col items-center gap-6">
            <Tabs value=period on_value_change=move |next| period.set(next)>
                <TabsList class="w-full">
                    <TabsTrigger value="daily" class="gap-1.5">
                        <Icon icon=lucide::CALENDAR_ICON class="size-3.5" />
                        "Daily"
                    </TabsTrigger>
                    <TabsTrigger value="weekly" class="gap-1.5">
                        <Icon icon=lucide::SQUARE_CHECK_ICON class="size-4" />
                        "Weekly"
                    </TabsTrigger>
                    <TabsTrigger value="monthly" class="gap-1.5">
                        <Icon icon=lucide::USERS_ICON class="size-4" />
                        "Monthly"
                    </TabsTrigger>
                    <TabsTrigger value="yearly" class="gap-1.5">
                        <Icon icon=lucide::CALENDAR_CLOCK_ICON class="size-3.5" />
                        "Yearly"
                    </TabsTrigger>
                </TabsList>
                <TabsContent value="daily">
                    <Card>
                        <CardContent class="text-center">
                            <p class="text-3xl font-bold">"1,284"</p>
                            <p class="text-muted-foreground mt-1 text-sm">"Visitors today"</p>
                        </CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="weekly">
                    <Card>
                        <CardContent class="text-center">
                            <p class="text-3xl font-bold">"8,942"</p>
                            <p class="text-muted-foreground mt-1 text-sm">"Visitors this week"</p>
                        </CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="monthly">
                    <Card>
                        <CardContent class="text-center">
                            <p class="text-3xl font-bold">"32,156"</p>
                            <p class="text-muted-foreground mt-1 text-sm">"Visitors this month"</p>
                        </CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="yearly">
                    <Card>
                        <CardContent class="text-center">
                            <p class="text-3xl font-bold">"384,721"</p>
                            <p class="text-muted-foreground mt-1 text-sm">"Visitors this year"</p>
                        </CardContent>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    }
}
