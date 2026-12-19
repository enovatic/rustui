use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Workspace {
    name: &'static str,
    plan: &'static str,
    initials: &'static str,
    avatar: &'static str,
}

const WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "ReUI Labs",
        plan: "Pro",
        initials: "RL",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
    },
    Workspace {
        name: "Acme Robotics",
        plan: "Team",
        initials: "AR",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
    },
    Workspace {
        name: "Personal",
        plan: "Free",
        initials: "PS",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
    },
];

/// Label, icon, badge and whether this is the current page.
const NAV: [(&str, IconData, Option<u32>, bool); 6] = [
    ("Overview", lucide::LAYOUT_DASHBOARD_ICON, None, false),
    ("Inbox", lucide::INBOX_ICON, Some(12), false),
    ("Deployments", lucide::ROCKET_ICON, None, true),
    ("Analytics", lucide::BAR_CHART3_ICON, None, false),
    ("Logs", lucide::FILE_TEXT_ICON, Some(3), false),
    ("Storage", lucide::LAYERS_ICON, None, false),
];

const PROJECTS: [&str; 4] = ["Checkout API", "Design system", "Marketing site", "Edge cache"];

/// Title, branch, time and whether it failed.
const DEPLOYMENTS: [(&str, &str, &str, bool); 4] = [
    ("Tighten the webhook retry window", "main", "12m ago", false),
    ("Split the pricing bundle", "release/2.8", "1h ago", false),
    ("Move invoices to the edge cache", "feat/edge", "3h ago", true),
    ("Add locale fallbacks to search", "main", "Yesterday", false),
];

const STATS: [(&str, &str); 3] = [("Build time", "42s"), ("Success rate", "99.2%"), ("Open PRs", "7")];

/// Highlights the row while its menu is open.
const OPEN_ROW: &str = "aria-expanded:bg-sidebar-accent aria-expanded:text-sidebar-accent-foreground";

const MARK: &str = r#"<circle cx="70.634" cy="29.8334" r="4.69799" fill="currentColor"></circle><path fill-rule="evenodd" clip-rule="evenodd" d="M25.668 57.0144V29.8332C25.668 27.2386 27.7713 25.1352 30.366 25.1352C32.9606 25.1352 35.0639 27.2386 35.0639 29.8332V57.0144C35.0639 61.833 38.9702 65.7392 43.7888 65.7392H57.2116C62.0302 65.7392 65.9364 61.833 65.9364 57.0144V43.7258C65.9364 41.1312 68.0398 39.0278 70.6344 39.0278C73.229 39.0278 75.3324 41.1312 75.3324 43.7258V57.0144C75.3324 67.0222 67.2194 75.1352 57.2116 75.1352H43.7888C33.7809 75.1352 25.668 67.0222 25.668 57.0144Z" fill="currentColor"></path>"#;

#[component]
fn BrandMark(#[prop(optional)] class: &'static str) -> impl IntoView {
    let tile = "bg-sidebar-primary text-sidebar-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-md";
    view! {
        <span aria-hidden="true" class=cn!(tile, class).to_string()>
            <svg
                viewBox="25.5002 25.1352 50 50"
                fill="none"
                xmlns="http://www.w3.org/2000/svg"
                class="size-3"
                inner_html=MARK
            ></svg>
        </span>
    }
}

/// No `aria-label` on the trigger: it would replace the workspace name a screen reader gets from the text.
#[component]
fn WorkspaceSwitcher(workspace: RwSignal<Workspace>) -> impl IntoView {
    let trigger = sidebar_menu_button_as(SidebarMenuButtonVariant::Default, SidebarMenuButtonSize::Lg);
    view! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger render=trigger class=OPEN_ROW>
                        <BrandMark class="size-8 rounded-lg [&>svg]:size-4" />
                        // Without `min-w-0`, a long name would push the chevron out of the column.
                        <span class="grid min-w-0 flex-1 text-left leading-tight">
                            <span class="truncate text-sm font-medium">{move || workspace.get().name}</span>
                            <span class="text-sidebar-foreground/70 truncate text-xs">
                                {move || workspace.get().plan}" plan"
                            </span>
                        </span>
                        <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="ml-auto opacity-60" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side=Side::Bottom align=Align::Start>
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>"Workspaces"</DropdownMenuLabel>
                            {WORKSPACES
                                .map(|item| {
                                    view! {
                                        <DropdownMenuItem on:click=move |_| workspace.set(item)>
                                            <Avatar size=AvatarSize::Sm>
                                                <AvatarImage src=item.avatar alt="" />
                                                <AvatarFallback>{item.initials}</AvatarFallback>
                                            </Avatar>
                                            <span class="truncate">{item.name}</span>
                                            {move || {
                                                (workspace.get() == item)
                                                    .then(|| view! { <Icon icon=lucide::CHECK_ICON class="ml-auto size-3.5" /> })
                                            }}
                                        </DropdownMenuItem>
                                    }
                                })
                                .collect_view()}
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::PLUS_ICON />
                                "New workspace"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

#[component]
fn WorkspaceNav() -> impl IntoView {
    view! {
        <SidebarGroup>
            <SidebarGroupLabel>"Workspace"</SidebarGroupLabel>
            <SidebarGroupContent>
                <SidebarMenu>
                    {NAV
                        .map(|(label, icon, badge, current)| {
                            view! {
                                <SidebarMenuItem>
                                    <SidebarMenuButton render=As::a().attr("href", "#") is_active=current>
                                        <Icon icon=icon />
                                        <span>{label}</span>
                                    </SidebarMenuButton>
                                    // Beside the button, so that the link keeps its own name.
                                    {badge.map(|count| view! { <SidebarMenuBadge>{count}</SidebarMenuBadge> })}
                                </SidebarMenuItem>
                            }
                        })
                        .collect_view()}
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    }
}

#[component]
fn ProjectNav() -> impl IntoView {
    view! {
        <SidebarGroup>
            <SidebarGroupLabel>"Projects"</SidebarGroupLabel>
            <SidebarGroupAction attr:r#type="button">
                <Icon icon=lucide::PLUS_ICON />
                <span class="sr-only">"New project"</span>
            </SidebarGroupAction>
            <SidebarGroupContent>
                <SidebarMenu>
                    {PROJECTS
                        .map(|name| {
                            // Hidden until hover from 768px up; a touch screen always shows it.
                            let actions = sidebar_menu_action_as(true).attr("aria-label", format!("Actions for {name}"));
                            view! {
                                <SidebarMenuItem>
                                    <SidebarMenuButton render=As::a().attr("href", "#")>
                                        <Icon icon=lucide::FOLDER_ICON />
                                        <span>{name}</span>
                                    </SidebarMenuButton>
                                    <DropdownMenu>
                                        <DropdownMenuTrigger render=actions>
                                            <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent side=Side::Right align=Align::Start>
                                            <DropdownMenuGroup>
                                                <DropdownMenuItem>"Rename"</DropdownMenuItem>
                                                <DropdownMenuItem>
                                                    <Icon icon=lucide::COPY_ICON />
                                                    "Duplicate"
                                                </DropdownMenuItem>
                                            </DropdownMenuGroup>
                                            <DropdownMenuSeparator />
                                            <DropdownMenuGroup>
                                                <DropdownMenuItem>
                                                    <Icon icon=lucide::ARCHIVE_ICON />
                                                    "Archive"
                                                </DropdownMenuItem>
                                            </DropdownMenuGroup>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </SidebarMenuItem>
                            }
                        })
                        .collect_view()}
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    }
}

#[component]
fn AccountMenu() -> impl IntoView {
    let trigger = sidebar_menu_button_as(SidebarMenuButtonVariant::Default, SidebarMenuButtonSize::Lg);
    view! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <DropdownMenuTrigger render=trigger class=OPEN_ROW>
                        <Avatar>
                            <AvatarImage src="https://github.com/shadcn.png" alt="" />
                            <AvatarFallback>"NR"</AvatarFallback>
                        </Avatar>
                        <span class="grid min-w-0 flex-1 text-left leading-tight">
                            <span class="truncate text-sm font-medium">"Nadia Rahman"</span>
                            <span class="text-sidebar-foreground/70 truncate text-xs">"nadia@reui.io"</span>
                        </span>
                        <Icon icon=lucide::MORE_HORIZONTAL_ICON class="ml-auto opacity-60" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side=Side::Right align=Align::End>
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>"Nadia Rahman"</DropdownMenuLabel>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::USER_ICON />
                                "Profile"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CREDIT_CARD_ICON />
                                "Billing"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::BELL_ICON />
                                "Notifications"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::LOG_OUT_ICON />
                                "Sign out"
                                <DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

#[component]
fn DeploymentRow(title: &'static str, branch: &'static str, time: &'static str, failed: bool) -> impl IntoView {
    let (icon, tone, outcome) = if failed {
        (lucide::ALERT_CIRCLE_ICON, "text-destructive size-3.5 shrink-0", "Failed")
    } else {
        (lucide::CIRCLE_CHECK_ICON, "text-success size-3.5 shrink-0", "Succeeded")
    };
    view! {
        <div class="flex items-center gap-2 text-sm">
            <Icon icon=icon class=tone />
            <span class="sr-only">{outcome}</span>
            <span class="min-w-0 flex-1 truncate">{title}</span>
            <span class="text-muted-foreground hidden shrink-0 text-xs sm:inline">{branch}</span>
            <span class="text-muted-foreground shrink-0 text-xs">{time}</span>
        </div>
    }
}

#[component]
fn Workbench(workspace: RwSignal<Workspace>) -> impl IntoView {
    view! {
        // `min-w-0`: a long breadcrumb truncates instead of pushing the sidebar off the left edge.
        <SidebarInset class="min-w-0 overflow-hidden">
            <header class="flex h-12 shrink-0 items-center gap-2 border-b px-4">
                <SidebarTrigger class="-ml-1" />
                <Breadcrumb class="min-w-0">
                    <BreadcrumbList class="flex-nowrap">
                        <BreadcrumbItem class="min-w-0">
                            <BreadcrumbLink attr:href="#" class="truncate">
                                {move || workspace.get().name}
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage>"Deployments"</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-auto">
                    "Invite"
                </Button>
            </header>
            <div class="flex-1 overflow-auto p-4">
                <div class="grid gap-3 sm:grid-cols-3">
                    {STATS
                        .map(|(label, value)| {
                            view! {
                                <Card size=CardSize::Sm>
                                    <CardHeader>
                                        <CardDescription>{label}</CardDescription>
                                        <CardTitle>{value}</CardTitle>
                                    </CardHeader>
                                </Card>
                            }
                        })
                        .collect_view()}
                </div>
                <Card size=CardSize::Sm class="mt-3">
                    <CardHeader>
                        <CardTitle>"Recent deployments"</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <div class="flex flex-col gap-2.5">
                            {DEPLOYMENTS
                                .map(|(title, branch, time, failed)| {
                                    view! { <DeploymentRow title=title branch=branch time=time failed=failed /> }
                                })
                                .collect_view()}
                        </div>
                    </CardContent>
                </Card>
            </div>
        </SidebarInset>
    }
}

#[component]
pub fn CSidebar1() -> impl IntoView {
    let workspace = RwSignal::new(WORKSPACES[0]);
    view! {
        // The provider is as tall as the window unless both a height and a `min-h-*` are given.
        <SidebarProvider class="relative h-dvh min-h-0 w-full overflow-hidden">
            // The panel is fixed to the window by default: `absolute h-full` keeps it inside this frame.
            <Sidebar variant=SidebarVariant::Inset class="absolute h-full">
                <SidebarHeader>
                    <WorkspaceSwitcher workspace=workspace />
                </SidebarHeader>
                <SidebarContent attr:role="navigation" attr:aria-label="Workspace">
                    <WorkspaceNav />
                    <ProjectNav />
                </SidebarContent>
                <SidebarFooter>
                    <SidebarSeparator class="mx-0" />
                    <AccountMenu />
                </SidebarFooter>
            </Sidebar>
            <Workbench workspace=workspace />
        </SidebarProvider>
    }
}
