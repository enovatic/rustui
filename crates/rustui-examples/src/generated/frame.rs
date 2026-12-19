// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/frame (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CFrame1() -> impl IntoView {
    view! {
        <Frame class="w-full">
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Description for the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Section title 2"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Section footer"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame2() -> impl IntoView {
    view! {
        <Frame class="w-full">
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Description for the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Separated panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Separated panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame3() -> impl IntoView {
    view! {
        <Frame class="w-full" stacked=true>
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Description for the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Stacked panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Stacked panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame4() -> impl IntoView {
    view! {
        <Frame class="w-full" stacked=true dense=true>
            <FrameHeader>
                <FrameTitle>"Section header"</FrameTitle>
                <FrameDescription>"Description for the section"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Stacked panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Stacked panel"</h2>
                <p class="text-muted-foreground text-sm">"Section description"</p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame5() -> impl IntoView {
    view! {
        <Frame class="w-full" stacked=true>
            <Collapsible default_open=true class="group/collapsible">
                <CollapsibleTrigger class="w-full">
                    <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                        <FrameTitle>"Start"</FrameTitle>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 transition-transform duration-200 group-data-open/collapsible:rotate-90" />
                    </FrameHeader>
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <FramePanel>
                        <p class="text-muted-foreground text-sm">
                            "Initialize run to answer a user question using uploaded files and the knowledge base; cite sources when relevant."
                        </p>
                    </FramePanel>
                </CollapsibleContent>
            </Collapsible>
        </Frame>
    }
}

#[component]
pub fn CFrame6() -> impl IntoView {
    view! {
        <Frame class="w-full" variant=FrameVariant::Ghost>
            <FrameHeader>
                <FrameTitle>"No Outer Border"</FrameTitle>
                <FrameDescription>
                    r#"This frame uses variant="ghost" to remove the outer border."#
                </FrameDescription>
            </FrameHeader>
            <FramePanel>
                <p class="text-muted-foreground text-sm">
                    "The outer container of this frame has no border, only the background and panels are visible."
                </p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame7() -> impl IntoView {
    view! {
        <Frame dense=true class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Inventory Check"</FrameTitle>
                <FrameDescription>"Real-time stock monitoring"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Warehouse A"</h2>
                <p class="text-muted-foreground text-sm">
                    "Dense mode removes outer padding for a more compact appearance."
                </p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame8() -> impl IntoView {
    view! {
        <Frame stacked=true class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Server Logs"</FrameTitle>
                <FrameDescription>"Recent activity and errors"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Auth Service"</h2>
                <p class="text-muted-foreground text-sm">"Successfully logged in user: admin"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Database"</h2>
                <p class="text-muted-foreground text-sm">"Query execution time: 12ms"</p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Storage"</h2>
                <p class="text-muted-foreground text-sm">"Upload complete: image.png"</p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame9() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Xs class="w-full max-w-xs">
            <FrameHeader>
                <FrameTitle>"Project Configuration"</FrameTitle>
                <FrameDescription>"Adjust your environment settings"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Environment Variables"</h2>
                <p class="text-muted-foreground text-sm">
                    "XS spacing is ideal for high-density toolbars and property panels."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Updated 2m ago"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame10() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Sm class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Database Overview"</FrameTitle>
                <FrameDescription>"Monitoring system health and performance"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Live Connections"</h2>
                <p class="text-muted-foreground text-sm">
                    "Small spacing provides a balanced layout for sidebar widgets and secondary dashboards."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Status: Operational"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame11() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"User Profile"</FrameTitle>
                <FrameDescription>"Manage your personal account details"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Account Security"</h2>
                <p class="text-muted-foreground text-sm">
                    "Default spacing is the standard for primary application content and main dialogs."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Last login: Today at 4:30 PM"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame12() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Lg class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"System Analytics"</FrameTitle>
                <FrameDescription>"Global traffic and usage patterns"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Performance Metrics"</h2>
                <p class="text-muted-foreground text-sm">
                    "Large spacing creates a focused, airy feel suitable for marketing pages or empty states."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"View full report"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame13() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-sm)]">
            <FrameHeader>
                <FrameTitle>"Network Diagnostics"</FrameTitle>
                <FrameDescription>"Analyzing real-time socket connections"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Port Status"</h2>
                <p class="text-muted-foreground text-sm">
                    "Small radius gives a sharp, precise look, perfect for technical dashboards and data grids."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Scan completed"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame14() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-md)]">
            <FrameHeader>
                <FrameTitle>"Media Library"</FrameTitle>
                <FrameDescription>"Manage your assets and downloads"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Storage Capacity"</h2>
                <p class="text-muted-foreground text-sm">
                    "Medium radius is a versatile middle ground between sharp and rounded aesthetics."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"75% of 100GB used"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame15() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-lg)]">
            <FrameHeader>
                <FrameTitle>"Team Collaboration"</FrameTitle>
                <FrameDescription>"Invite and manage workspace members"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Active Members"</h2>
                <p class="text-muted-foreground text-sm">
                    "Large radius offers a modern, friendly appearance for social and collaborative interfaces."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"3 members online"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame16() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm">
            <FrameHeader>
                <FrameTitle>"Default Layout"</FrameTitle>
                <FrameDescription>"Standard component curvature"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Standard Settings"</h2>
                <p class="text-muted-foreground text-sm">
                    "The default radius matches the overall design system for consistent application feel."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"System default applied"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame17() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm [--frame-radius:var(--radius-2xl)]">
            <FrameHeader>
                <FrameTitle>"Creative Portfolio"</FrameTitle>
                <FrameDescription>"Showcasing visual art and design"</FrameDescription>
            </FrameHeader>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Gallery View"</h2>
                <p class="text-muted-foreground text-sm">
                    "2XL radius provides a very soft, organic look suitable for creative portfolios and landing pages."
                </p>
            </FramePanel>
            <FrameFooter>
                <p class="text-muted-foreground text-sm">"Browse 12 projects"</p>
            </FrameFooter>
        </Frame>
    }
}

#[component]
pub fn CFrame18() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm">
            <FramePanel>
                <h2 class="text-sm font-semibold">"Account Snapshot"</h2>
                <p class="text-muted-foreground text-sm">
                    "Active seats, usage limits, and billing status are ready for review."
                </p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Team Activity"</h2>
                <p class="text-muted-foreground text-sm">
                    "24 members signed in this week with no unresolved security alerts."
                </p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CFrame19() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-sm" stacked=true>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Account Snapshot"</h2>
                <p class="text-muted-foreground text-sm">
                    "Active seats, usage limits, and billing status are ready for review."
                </p>
            </FramePanel>
            <FramePanel>
                <h2 class="text-sm font-semibold">"Team Activity"</h2>
                <p class="text-muted-foreground text-sm">
                    "24 members signed in this week with no unresolved security alerts."
                </p>
            </FramePanel>
        </Frame>
    }
}
