use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTabs5() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-6">
            <Tabs default_value="account">
                <TabsList>
                    <TabsTrigger value="account">
                        <Icon icon=lucide::USER_ICON />
                        "Account"
                    </TabsTrigger>
                    <TabsTrigger value="password">
                        <Icon icon=lucide::LOCK_ICON />
                        "Password"
                    </TabsTrigger>
                    <TabsTrigger value="settings">
                        <Icon icon=lucide::SETTINGS_ICON />
                        "Settings"
                    </TabsTrigger>
                </TabsList>
                <TabsContent value="account">
                    <Card>
                        <CardHeader class="pb-3">
                            <CardTitle class="text-base">"Account"</CardTitle>
                            <CardDescription class="text-sm">
                                "Update your account information."
                            </CardDescription>
                        </CardHeader>
                        <CardContent class="space-y-4">
                            <div class="space-y-2">
                                <Label html_for="icons-name" class="text-sm">"Name"</Label>
                                <Input attr:id="icons-name" attr:value="Sarah Johnson" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="icons-email" class="text-sm">"Email"</Label>
                                <Input attr:id="icons-email" r#type="email" attr:value="sarah.johnson@example.com" class="h-9" />
                            </div>
                        </CardContent>
                        <CardFooter class="pt-3">
                            <Button size=ButtonSize::Sm>"Save changes"</Button>
                        </CardFooter>
                    </Card>
                </TabsContent>
                <TabsContent value="password">
                    <Card>
                        <CardHeader class="pb-3">
                            <CardTitle class="text-base">"Password"</CardTitle>
                            <CardDescription class="text-sm">"Change your password here."</CardDescription>
                        </CardHeader>
                        <CardContent class="space-y-4">
                            <div class="space-y-2">
                                <Label html_for="icons-current" class="text-sm">"Current password"</Label>
                                <Input attr:id="icons-current" r#type="password" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="icons-new" class="text-sm">"New password"</Label>
                                <Input attr:id="icons-new" r#type="password" class="h-9" />
                            </div>
                        </CardContent>
                        <CardFooter class="pt-3">
                            <Button size=ButtonSize::Sm>"Update password"</Button>
                        </CardFooter>
                    </Card>
                </TabsContent>
                <TabsContent value="settings">
                    <Card>
                        <CardHeader class="pb-3">
                            <CardTitle class="text-base">"Settings"</CardTitle>
                            <CardDescription class="text-sm">"Manage your preferences."</CardDescription>
                        </CardHeader>
                        <CardContent class="space-y-4">
                            <div class="space-y-2">
                                <Label html_for="icons-theme" class="text-sm">"Theme"</Label>
                                <Input attr:id="icons-theme" attr:value="Light" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="icons-language" class="text-sm">"Language"</Label>
                                <Input attr:id="icons-language" attr:value="English" class="h-9" />
                            </div>
                        </CardContent>
                        <CardFooter class="pt-3">
                            <Button size=ButtonSize::Sm>"Save settings"</Button>
                        </CardFooter>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    }
}
