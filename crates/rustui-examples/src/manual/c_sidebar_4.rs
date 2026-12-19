use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

/// Name, initials and picture.
const ASSIGNEES: [(&str, &str, &str); 3] = [
    ("Mara Ellison", "ME", "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80"),
    ("Tobias Reiner", "TR", "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80"),
    ("Priya Raman", "PR", "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80"),
];

const LINKED: [(&str, u32, IconData); 4] = [
    ("Sub-tasks", 6, lucide::LIST_CHECKS_ICON),
    ("Pull requests", 2, lucide::GIT_PULL_REQUEST_ARROW_ICON),
    ("Incidents", 1, lucide::BUG_ICON),
    ("Docs", 3, lucide::BOOK_OPEN_ICON),
];

const ACTIVITY: [(&str, &str, IconData); 3] = [
    ("Priya requested changes", "2h", lucide::MESSAGE_SQUARE_ICON),
    ("Deployed to staging", "5h", lucide::ROCKET_ICON),
    ("Mara took ownership", "Yesterday", lucide::USER_PLUS_ICON),
];

#[component]
fn AssigneeRow(name: &'static str, initials: &'static str, avatar: &'static str) -> impl IntoView {
    let actions = sidebar_menu_action_as(true).attr("aria-label", format!("Actions for {name}"));
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton render=As::a().attr("href", "#")>
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src=avatar alt="" />
                    <AvatarFallback>{initials}</AvatarFallback>
                </Avatar>
                <span>{name}</span>
            </SidebarMenuButton>
            <DropdownMenu>
                <DropdownMenuTrigger render=actions>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                </DropdownMenuTrigger>
                // To the left: the panel already touches the right edge.
                <DropdownMenuContent side=Side::Left align=Align::Start>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Make owner"</DropdownMenuItem>
                        <DropdownMenuItem>"Notify"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>"Remove"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </SidebarMenuItem>
    }
}

#[component]
fn Inspector() -> impl IntoView {
    view! {
        <Sidebar side=Side::Right variant=SidebarVariant::Floating class="absolute h-full">
            <SidebarHeader>
                <div class="flex items-center gap-2">
                    <span class="truncate text-sm font-medium">"Details"</span>
                    <Badge variant=BadgeVariant::WarningLight class="ml-auto shrink-0">
                        "In review"
                    </Badge>
                </div>
            </SidebarHeader>
            <SidebarContent attr:role="complementary" attr:aria-label="Issue details">
                <SidebarGroup>
                    <SidebarGroupLabel>"Assignees"</SidebarGroupLabel>
                    <SidebarGroupAction attr:r#type="button">
                        <Icon icon=lucide::USER_PLUS_ICON />
                        <span class="sr-only">"Add assignee"</span>
                    </SidebarGroupAction>
                    <SidebarGroupContent>
                        <SidebarMenu>
                            {ASSIGNEES
                                .map(|(name, initials, avatar)| {
                                    view! { <AssigneeRow name=name initials=initials avatar=avatar /> }
                                })
                                .collect_view()}
                        </SidebarMenu>
                    </SidebarGroupContent>
                </SidebarGroup>
                <SidebarGroup>
                    <SidebarGroupLabel>"Linked work"</SidebarGroupLabel>
                    <SidebarGroupContent>
                        <SidebarMenu>
                            {LINKED
                                .map(|(label, count, icon)| {
                                    view! {
                                        <SidebarMenuItem>
                                            <SidebarMenuButton render=As::a().attr("href", "#")>
                                                <Icon icon=icon />
                                                <span>{label}</span>
                                            </SidebarMenuButton>
                                            <SidebarMenuBadge>{count}</SidebarMenuBadge>
                                        </SidebarMenuItem>
                                    }
                                })
                                .collect_view()}
                        </SidebarMenu>
                    </SidebarGroupContent>
                </SidebarGroup>
                <SidebarGroup>
                    <SidebarGroupLabel>"Activity"</SidebarGroupLabel>
                    <SidebarGroupContent>
                        <SidebarMenu>
                            {ACTIVITY
                                .map(|(label, time, icon)| {
                                    view! {
                                        <SidebarMenuItem>
                                            <SidebarMenuButton render=As::a().attr("href", "#")>
                                                <Icon icon=icon />
                                                // The button truncates its last span: here the first one must shrink.
                                                <span class="min-w-0 flex-1 truncate">{label}</span>
                                                <span class="text-sidebar-foreground/60 shrink-0 text-xs">{time}</span>
                                            </SidebarMenuButton>
                                        </SidebarMenuItem>
                                    }
                                })
                                .collect_view()}
                        </SidebarMenu>
                    </SidebarGroupContent>
                </SidebarGroup>
            </SidebarContent>
            <SidebarFooter>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="w-full">
                    "Open in board"
                </Button>
            </SidebarFooter>
        </Sidebar>
    }
}

#[component]
fn IssueView() -> impl IntoView {
    view! {
        <SidebarInset class="min-w-0 overflow-hidden">
            <header class="flex h-12 shrink-0 items-center gap-2 border-b px-4">
                <span class="text-muted-foreground shrink-0 text-xs font-medium tabular-nums">"ENG-2481"</span>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-auto">
                    "Share"
                </Button>
                <SidebarTrigger />
            </header>
            <div class="min-w-0 flex-1 overflow-auto px-4 py-4">
                <h1 class="text-base font-medium">"Retry failed webhook deliveries"</h1>
                <p class="text-muted-foreground mt-2 max-w-prose text-sm">
                    "Deliveries that fail on a 5xx are dropped after the first attempt, so a customer whose endpoint restarts during a deploy never sees the event again."
                </p>
                <p class="text-muted-foreground mt-2 max-w-prose text-sm">
                    "Queue the failures and retry them with a backoff, then surface the attempt count on the delivery record."
                </p>
                <div class="mt-4 flex flex-wrap gap-2">
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm>
                        <Icon icon=lucide::MESSAGE_SQUARE_ICON />
                        "Comment"
                    </Button>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm>
                        <Icon icon=lucide::PAPERCLIP_ICON />
                        "Attach"
                    </Button>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm>
                        <Icon icon=lucide::EYE_ICON />
                        "Watch"
                    </Button>
                </div>
            </div>
        </SidebarInset>
    }
}

#[component]
pub fn CSidebar4() -> impl IntoView {
    view! {
        <SidebarProvider class="relative h-dvh min-h-0 w-full overflow-hidden">
            // The page first: the room a sidebar takes follows its place in the row, not its `side`.
            <IssueView />
            <Inspector />
        </SidebarProvider>
    }
}
