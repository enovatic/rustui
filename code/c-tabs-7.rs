use leptos::prelude::*;
use rustui::*;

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
