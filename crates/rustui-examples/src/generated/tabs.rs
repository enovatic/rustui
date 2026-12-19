// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/tabs (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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

#[component]
pub fn CTabs3() -> impl IntoView {
    view! {
        <div class="w-full max-w-lg">
            <Tabs default_value="account" orientation=Orientation::Vertical class="gap-5">
                <TabsList class="w-40 shrink-0">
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
                                <Label html_for="vertical-name" class="text-sm">"Name"</Label>
                                <Input attr:id="vertical-name" attr:value="Emma Wilson" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="vertical-email" class="text-sm">"Email"</Label>
                                <Input attr:id="vertical-email" r#type="email" attr:value="emma.wilson@example.com" class="h-9" />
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
                                <Label html_for="vertical-current" class="text-sm">"Current password"</Label>
                                <Input attr:id="vertical-current" r#type="password" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="vertical-new" class="text-sm">"New password"</Label>
                                <Input attr:id="vertical-new" r#type="password" class="h-9" />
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
                                <Label html_for="vertical-theme" class="text-sm">"Theme"</Label>
                                <Input attr:id="vertical-theme" attr:value="Light" class="h-9" />
                            </div>
                            <div class="space-y-2">
                                <Label html_for="vertical-language" class="text-sm">"Language"</Label>
                                <Input attr:id="vertical-language" attr:value="English" class="h-9" />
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

#[component]
pub fn CTabs7() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            <Tabs default_value="inbox">
                <TabsList variant=TabsListVariant::Line class="mb-3.5 w-full">
                    <TabsTrigger value="inbox" class="gap-2">
                        "Inbox"
                        <Badge variant=BadgeVariant::PrimaryLight size=BadgeSize::Sm>"12"</Badge>
                    </TabsTrigger>
                    <TabsTrigger value="drafts" class="gap-2">
                        "Drafts"
                        <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"3"</Badge>
                    </TabsTrigger>
                    <TabsTrigger value="sent" class="gap-2">"Sent"</TabsTrigger>
                    <TabsTrigger value="spam" class="gap-2">
                        "Spam"
                        <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>"24"</Badge>
                    </TabsTrigger>
                </TabsList>
                <TabsContent value="inbox">
                    <Card>
                        <CardContent>"12 unread messages in your inbox."</CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="drafts">
                    <Card>
                        <CardContent>"3 drafts waiting to be sent."</CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="sent">
                    <Card>
                        <CardContent>"All sent messages appear here."</CardContent>
                    </Card>
                </TabsContent>
                <TabsContent value="spam">
                    <Card>
                        <CardContent>"24 spam messages detected."</CardContent>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    }
}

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
