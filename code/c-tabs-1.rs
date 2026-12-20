use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTabs1() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-6">
            <Tabs default_value="account">
                <TabsList>
                    <TabsTrigger value="account">"Account"</TabsTrigger>
                    <TabsTrigger value="password">"Password"</TabsTrigger>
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
                                <Label html_for="name" class="text-sm">"Name"</Label>
                                <Input attr:id="name" attr:value="Sarah Johnson" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="username" class="text-sm">"Username"</Label>
                                <Input attr:id="username" attr:value="@sarahj" class="h-9" />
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
                                <Label html_for="current" class="text-sm">"Current password"</Label>
                                <Input attr:id="current" r#type="password" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="new" class="text-sm">"New password"</Label>
                                <Input attr:id="new" r#type="password" class="h-9" />
                            </div>
                        </CardContent>
                        <CardFooter class="pt-3">
                            <Button size=ButtonSize::Sm>"Update password"</Button>
                        </CardFooter>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    }
}
