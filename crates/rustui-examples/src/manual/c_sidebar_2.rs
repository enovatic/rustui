use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

/// Label, icon, badge and whether this is the current page.
const NAV: [(&str, IconData, Option<u32>, bool); 7] = [
    ("Overview", lucide::LAYOUT_DASHBOARD_ICON, None, false),
    ("Inbox", lucide::INBOX_ICON, Some(12), false),
    ("Deployments", lucide::ROCKET_ICON, None, true),
    ("Monitoring", lucide::ACTIVITY_ICON, None, false),
    ("Analytics", lucide::BAR_CHART3_ICON, None, false),
    ("Audit log", lucide::SHIELD_CHECK_ICON, None, false),
    ("Settings", lucide::SETTINGS_ICON, None, false),
];

const MONITORS: [(&str, &str, IconData); 3] = [
    ("Edge network", "99.99%", lucide::GLOBE_ICON),
    ("Webhook delivery", "42ms p95", lucide::ZAP_ICON),
    ("Background jobs", "12 queued", lucide::DATABASE_ICON),
];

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

/// The tooltip only shows once the rail is collapsed, when it is the only name a mouse user can see.
#[component]
fn RailNav() -> impl IntoView {
    view! {
        <SidebarGroup>
            <SidebarGroupLabel>"Platform"</SidebarGroupLabel>
            <SidebarGroupContent>
                <SidebarMenu>
                    {NAV
                        .map(|(label, icon, badge, current)| {
                            view! {
                                <SidebarMenuItem>
                                    <SidebarMenuButton
                                        render=As::a().attr("href", "#")
                                        is_active=current
                                        tooltip=label
                                    >
                                        <Icon icon=icon />
                                        <span>{label}</span>
                                    </SidebarMenuButton>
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

/// A large row keeps no padding once collapsed, so a 32px tile fills it exactly.
#[component]
fn LargeRow(name: &'static str, detail: &'static str, children: Children) -> impl IntoView {
    view! {
        <SidebarMenu>
            <SidebarMenuItem>
                <SidebarMenuButton
                    size=SidebarMenuButtonSize::Lg
                    tooltip=name
                    render=As::a().attr("href", "#")
                >
                    {children()}
                    // Out of the line once collapsed, but still read out as the name of the link.
                    <span class="grid min-w-0 flex-1 text-left leading-tight group-data-[collapsible=icon]:sr-only">
                        <span class="truncate text-sm font-medium">{name}</span>
                        <span class="text-sidebar-foreground/70 truncate text-xs">{detail}</span>
                    </span>
                </SidebarMenuButton>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

#[component]
pub fn CSidebar2() -> impl IntoView {
    view! {
        <SidebarProvider class="relative h-dvh min-h-0 w-full overflow-hidden">
            <Sidebar collapsible=SidebarCollapsible::Icon class="absolute h-full">
                <SidebarHeader>
                    <LargeRow name="ReUI Labs" detail="Production">
                        <BrandMark class="size-8 rounded-lg [&>svg]:size-4" />
                    </LargeRow>
                </SidebarHeader>
                <SidebarContent attr:role="navigation" attr:aria-label="Primary">
                    <RailNav />
                </SidebarContent>
                <SidebarFooter>
                    <LargeRow name="Nadia Rahman" detail="Owner">
                        <Avatar>
                            <AvatarImage src="https://github.com/shadcn.png" alt="" />
                            <AvatarFallback>"NR"</AvatarFallback>
                        </Avatar>
                    </LargeRow>
                </SidebarFooter>
                // For the mouse only: the trigger in the header is the keyboard path.
                <SidebarRail />
            </Sidebar>
            <SidebarInset class="min-w-0 overflow-hidden">
                <header class="flex h-12 shrink-0 items-center gap-2 border-b px-3">
                    <SidebarTrigger />
                    <h2 class="truncate text-sm font-medium">"Deployments"</h2>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-auto">
                        "New deploy"
                    </Button>
                </header>
                <div class="min-w-0 flex-1 overflow-auto p-4">
                    <p class="text-muted-foreground max-w-prose text-sm">
                        "Every deploy runs against the edge network first. Collapse the rail with the panel button or the strip on its edge, and the labels give way to tooltips."
                    </p>
                    <dl class="mt-4 flex flex-col gap-3">
                        {MONITORS
                            .map(|(label, value, icon)| {
                                view! {
                                    <div class="flex items-center gap-2 text-sm">
                                        <dt class="flex min-w-0 flex-1 items-center gap-2">
                                            <Icon icon=icon class="text-muted-foreground size-4 shrink-0" />
                                            <span class="truncate">{label}</span>
                                        </dt>
                                        <dd class="shrink-0 tabular-nums">{value}</dd>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </dl>
                </div>
            </SidebarInset>
        </SidebarProvider>
    }
}
