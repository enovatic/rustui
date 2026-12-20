use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTabs4() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-6">
            <Tabs default_value="account" orientation=Orientation::Vertical class="gap-5">
                <TabsList variant=TabsListVariant::Line class="w-40 shrink-0">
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
                                <Label html_for="underline-vertical-name" class="text-sm">"Name"</Label>
                                <Input attr:id="underline-vertical-name" attr:value="Michael Brown" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="underline-vertical-email" class="text-sm">"Email"</Label>
                                <Input attr:id="underline-vertical-email" r#type="email" attr:value="michael.brown@example.com" class="h-9" />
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
                                <Label html_for="underline-vertical-current" class="text-sm">
                                    "Current password"
                                </Label>
                                <Input attr:id="underline-vertical-current" r#type="password" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="underline-vertical-new" class="text-sm">
                                    "New password"
                                </Label>
                                <Input attr:id="underline-vertical-new" r#type="password" class="h-9" />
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
                                <Label html_for="underline-vertical-theme" class="text-sm">"Theme"</Label>
                                <Input attr:id="underline-vertical-theme" attr:value="Light" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="underline-vertical-language" class="text-sm">
                                    "Language"
                                </Label>
                                <Input attr:id="underline-vertical-language" attr:value="English" class="h-9" />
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
