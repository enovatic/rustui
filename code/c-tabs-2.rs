use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTabs2() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-6">
            <Tabs default_value="account">
                <TabsList variant=TabsListVariant::Line class="mb-3.5 w-full">
                    <TabsTrigger value="account">"Account"</TabsTrigger>
                    <TabsTrigger value="password">"Password"</TabsTrigger>
                    <TabsTrigger value="settings">"Settings"</TabsTrigger>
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
                                <Label html_for="underline-name" class="text-sm">"Name"</Label>
                                <Input attr:id="underline-name" attr:value="Alex Chen" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="underline-email" class="text-sm">"Email"</Label>
                                <Input attr:id="underline-email" r#type="email" attr:value="alex.chen@example.com" class="h-9" />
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
                                <Label html_for="underline-current" class="text-sm">"Current password"</Label>
                                <Input attr:id="underline-current" r#type="password" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="underline-new" class="text-sm">"New password"</Label>
                                <Input attr:id="underline-new" r#type="password" class="h-9" />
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
                                <Label html_for="underline-theme" class="text-sm">"Theme"</Label>
                                <Input attr:id="underline-theme" attr:value="Light" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="underline-language" class="text-sm">"Language"</Label>
                                <Input attr:id="underline-language" attr:value="English" class="h-9" />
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
