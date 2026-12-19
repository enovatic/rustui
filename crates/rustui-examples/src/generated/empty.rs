// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/empty (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty>
                <EmptyHeader>
                    <EmptyTitle>"No projects yet"</EmptyTitle>
                    <EmptyDescription>
                        "You haven't created any projects yet. Get started by creating your first project."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <div class="flex gap-2">
                        <Button render=As::a().attr("href", "#")>"Create project"</Button>
                        <Button variant=ButtonVariant::Outline>"Import project"</Button>
                    </div>
                    <Button variant=ButtonVariant::Link render=As::a().attr("href", "#") class="text-muted-foreground">
                        "Learn more"
                        {" "}
                        <Icon icon=lucide::ARROW_UP_RIGHT_ICON />
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="bg-muted">
                <EmptyHeader>
                    <EmptyTitle>"No results found"</EmptyTitle>
                    <EmptyDescription>
                        "No results found for your search. Try adjusting your search terms."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button>"Try again"</Button>
                    <Button variant=ButtonVariant::Link render=As::a().attr("href", "#") class="text-muted-foreground">
                        "Learn more"
                        {" "}
                        <Icon icon=lucide::ARROW_UP_RIGHT_ICON />
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="border">
                <EmptyHeader>
                    <EmptyTitle>"404 — Not Found"</EmptyTitle>
                    <EmptyDescription>
                        "The page you're looking for doesn't exist. Try searching for what you need below."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <InputGroup class="w-3/4">
                        <InputGroupInput attr:placeholder="Try searching for pages…" />
                        <InputGroupAddon>
                            <Icon icon=lucide::CIRCLE_DASHED_ICON />
                        </InputGroupAddon>
                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                            <Kbd>"/"</Kbd>
                        </InputGroupAddon>
                    </InputGroup>
                    <EmptyDescription>
                        "Need help? "
                        <a href="#">"Contact support"</a>
                    </EmptyDescription>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="border">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::FOLDER_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Nothing to see here"</EmptyTitle>
                    <EmptyDescription>
                        "No posts have been created yet. Get started by"
                        {" "}
                        <a href="#">"creating your first post"</a>
                        "."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline>
                        <Icon icon=lucide::PLUS_ICON attr:data-icon="inline-start" />
                        "New Post"
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Card class="w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Recent Documents"</CardTitle>
                    <CardDescription>"A list of your recently opened documents."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant=EmptyMediaVariant::Icon>
                                <Icon icon=lucide::FILE_ICON />
                            </EmptyMedia>
                            <EmptyTitle>"No documents yet"</EmptyTitle>
                            <EmptyDescription>"You haven't opened any documents recently."</EmptyDescription>
                        </EmptyHeader>
                        <EmptyContent>
                            <Button size=ButtonSize::Sm>"Create Document"</Button>
                        </EmptyContent>
                    </Empty>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CEmpty6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="w-full max-w-md border border-dashed py-12">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Upload files"</EmptyTitle>
                    <EmptyDescription>"Drag and drop files here, or click to browse."</EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                        <Icon icon=lucide::PLUS_ICON attr:data-icon="inline-start" />
                        "Browse Files"
                    </Button>
                    <EmptyDescription class="text-xs">"PNG, JPG, SVG up to 10MB"</EmptyDescription>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-16">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::INBOX_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Inbox zero"</EmptyTitle>
                    <EmptyDescription>"You're all caught up. No new messages."</EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Card class="w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Team Members"</CardTitle>
                    <CardDescription>"Manage your team and their permissions."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant=EmptyMediaVariant::Icon>
                                <Icon icon=lucide::USERS_ICON />
                            </EmptyMedia>
                            <EmptyTitle>"No team members"</EmptyTitle>
                            <EmptyDescription>
                                "Invite people to collaborate on this project."
                            </EmptyDescription>
                        </EmptyHeader>
                        <EmptyContent>
                            <Button size=ButtonSize::Sm>
                                <Icon icon=lucide::USER_PLUS_ICON attr:data-icon="inline-start" />
                                "Invite People"
                            </Button>
                        </EmptyContent>
                    </Empty>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CEmpty9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="bg-muted py-16">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::BELL_OFF_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"No notifications"</EmptyTitle>
                    <EmptyDescription>"When you get notifications, they'll show up here."</EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="border py-12">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::BAR_CHART3_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"No data yet"</EmptyTitle>
                    <EmptyDescription>
                        "Once your project starts receiving traffic, analytics will appear here."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <div class="flex gap-2">
                        <Button size=ButtonSize::Sm>"Connect Data Source"</Button>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"View Docs"</Button>
                    </div>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-16">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::BOOKMARK_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"No bookmarks"</EmptyTitle>
                    <EmptyDescription>
                        "Items you bookmark will be saved here for quick access."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Browse Items"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Card class="w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Tasks"</CardTitle>
                    <CardDescription>"Track and manage your to-dos."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant=EmptyMediaVariant::Icon>
                                <Icon icon=lucide::CIRCLE_CHECK_ICON />
                            </EmptyMedia>
                            <EmptyTitle>"All clear"</EmptyTitle>
                            <EmptyDescription>
                                "You have no pending tasks. Enjoy the downtime or create a new one."
                            </EmptyDescription>
                        </EmptyHeader>
                        <EmptyContent>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>
                                <Icon icon=lucide::PLUS_ICON attr:data-icon="inline-start" />
                                "New Task"
                            </Button>
                        </EmptyContent>
                    </Empty>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CEmpty13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <svg width="200" height="120" viewBox="0 0 200 120" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" inner_html={r##"<path d="M30 60 L68 60" class="stroke-muted-foreground/30" stroke-width="2" stroke-linecap="round" marker-end="url(#arrowhead)" /><polygon points="66,56 74,60 66,64" class="fill-muted-foreground/30" /><rect x="76" y="42" width="56" height="36" rx="18" class="stroke-primary/60 fill-primary/5 dark:fill-primary/10" stroke-width="2" /><circle cx="94" cy="60" r="12" class="fill-primary/40" /><circle cx="94" cy="60" r="6" class="fill-primary" /><path d="M134 60 Q150 60 158 48" class="stroke-muted-foreground/30" stroke-width="2" fill="none" stroke-linecap="round" /><circle cx="162" cy="44" r="3" class="fill-muted-foreground/20" /><path d="M134 60 Q150 60 158 72" class="stroke-muted-foreground/30" stroke-width="2" fill="none" stroke-linecap="round" /><circle cx="162" cy="76" r="3" class="fill-muted-foreground/20" /><circle cx="22" cy="60" r="2" class="fill-muted-foreground/20" /><circle cx="174" cy="44" r="2" class="fill-muted-foreground/15" /><circle cx="174" cy="76" r="2" class="fill-muted-foreground/15" />"##} />
                    </EmptyMedia>
                    <EmptyTitle>"No automations yet"</EmptyTitle>
                    <EmptyDescription>
                        "Hook up your favorite tools and let the automation magic begin."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button>"Create new automation"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <svg width="180" height="160" viewBox="0 0 180 160" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" inner_html={r##"<ellipse cx="90" cy="148" rx="60" ry="8" class="fill-muted-foreground/8 dark:fill-muted-foreground/5" /><path d="M30 40 L90 10 L160 45 L100 75 Z" class="fill-muted/80 dark:fill-muted/40 stroke-border" stroke-width="1.5" stroke-linejoin="round" /><path d="M30 40 L100 75 L100 110 L30 75 Z" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" stroke-linejoin="round" /><path d="M100 75 L160 45 L160 80 L100 110 Z" class="fill-background stroke-border" stroke-width="1.5" stroke-linejoin="round" /><circle cx="62" cy="35" r="4" class="fill-primary/20" /><line x1="72" y1="33" x2="105" y2="17" class="stroke-muted-foreground/20" stroke-width="4" stroke-linecap="round" /><line x1="110" y1="15" x2="130" y2="5" class="stroke-muted-foreground/15" stroke-width="4" stroke-linecap="round" /><circle cx="55" cy="50" r="4" class="fill-primary/30" /><line x1="65" y1="48" x2="100" y2="31" class="stroke-muted-foreground/20" stroke-width="4" stroke-linecap="round" /><line x1="105" y1="29" x2="135" y2="14" class="stroke-muted-foreground/12" stroke-width="4" stroke-linecap="round" /><circle cx="48" cy="65" r="4" class="fill-destructive/25" /><line x1="58" y1="63" x2="88" y2="48" class="stroke-muted-foreground/18" stroke-width="4" stroke-linecap="round" />"##} />
                    </EmptyMedia>
                    <EmptyTitle>"Be the first to share a thought"</EmptyTitle>
                    <EmptyDescription>
                        "Drop a comment on the canvas to get the conversation started."
                    </EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <div class="relative h-24 w-52" aria-hidden="true">
                            <div class="bg-muted/60 dark:bg-muted/30 border-border/50 absolute inset-x-6 top-0 h-6 rounded-t-lg border" />
                            <div class="bg-muted/80 dark:bg-muted/50 border-border/60 absolute inset-x-3 top-3 h-6 rounded-t-lg border" />
                            <div class="bg-background border-border absolute inset-x-0 top-6 flex h-16 items-center gap-3 rounded-lg border px-4 shadow-sm">
                                <div class="bg-muted size-8 shrink-0 rounded" />
                                <div class="flex flex-1 flex-col gap-1.5">
                                    <div class="bg-muted h-2.5 w-3/4 rounded" />
                                    <div class="bg-muted/60 h-2 w-1/2 rounded" />
                                </div>
                            </div>
                            <div class="from-background/0 via-background/60 to-background pointer-events-none absolute inset-x-0 bottom-0 h-8 bg-linear-to-b" />
                        </div>
                    </EmptyMedia>
                    <EmptyTitle>"No products"</EmptyTitle>
                    <EmptyDescription>
                        "No data here yet. We will notify you when there's an update."
                    </EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <div class="relative h-32 w-56" aria-hidden="true">
                            <div class="bg-muted/50 dark:bg-muted/25 border-border/40 absolute right-6 bottom-4 left-6 flex h-12 items-center gap-2.5 rounded-lg border px-3">
                                <div class="bg-muted-foreground/10 size-5 shrink-0 rounded" />
                                <div class="flex flex-1 flex-col gap-1">
                                    <div class="bg-muted-foreground/10 h-2 w-full rounded" />
                                    <div class="bg-muted-foreground/8 h-2 w-2/3 rounded" />
                                </div>
                            </div>
                            <div class="bg-muted/70 dark:bg-muted/40 border-border/50 absolute right-3 bottom-8 left-3 flex h-12 items-center gap-2.5 rounded-lg border px-3">
                                <div class="bg-muted-foreground/12 size-5 shrink-0 rounded" />
                                <div class="flex flex-1 flex-col gap-1">
                                    <div class="bg-muted-foreground/12 h-2 w-full rounded" />
                                    <div class="bg-muted-foreground/10 h-2 w-3/4 rounded" />
                                </div>
                            </div>
                            <div class="bg-background border-border absolute inset-x-0 bottom-12 flex h-14 items-center gap-3 rounded-lg border px-3.5 shadow-sm">
                                <div class="bg-muted size-7 shrink-0 rounded" />
                                <div class="flex flex-1 flex-col gap-1.5">
                                    <div class="bg-muted h-2.5 w-full rounded" />
                                    <div class="bg-muted/70 h-2 w-3/5 rounded" />
                                </div>
                            </div>
                            <div class="from-background/0 to-background pointer-events-none absolute inset-x-0 bottom-0 h-10 bg-linear-to-b" />
                        </div>
                    </EmptyMedia>
                    <EmptyTitle>"Looking for something?"</EmptyTitle>
                    <EmptyDescription>
                        "Type a keyword and we'll search through files, folders, #tags, and transcripts."
                    </EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty17() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <svg width="180" height="120" viewBox="0 0 180 120" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" inner_html={r##"<rect x="20" y="20" width="80" height="44" rx="12" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" /><path d="M36 64 L32 76 L48 64" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" stroke-linejoin="round" /><rect x="32" y="32" width="48" height="4" rx="2" class="fill-muted-foreground/20" /><rect x="32" y="42" width="36" height="4" rx="2" class="fill-muted-foreground/15" /><circle cx="32" cy="52" r="3" class="fill-muted-foreground/12" /><rect x="80" y="50" width="80" height="40" rx="12" class="fill-primary/10 dark:fill-primary/15 stroke-primary/30" stroke-width="1.5" /><path d="M144 90 L148 100 L132 90" class="fill-primary/10 dark:fill-primary/15 stroke-primary/30" stroke-width="1.5" stroke-linejoin="round" /><rect x="92" y="62" width="52" height="4" rx="2" class="fill-primary/20" /><rect x="92" y="72" width="32" height="4" rx="2" class="fill-primary/15" /><circle cx="14" cy="46" r="2" class="fill-muted-foreground/10" /><circle cx="168" cy="66" r="2" class="fill-primary/15" /><circle cx="110" cy="16" r="2.5" class="fill-muted-foreground/10" />"##} />
                    </EmptyMedia>
                    <EmptyTitle>"No messages yet"</EmptyTitle>
                    <EmptyDescription>
                        "Start a conversation with your team. Messages will appear here."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button>"Send a message"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty18() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <svg width="200" height="130" viewBox="0 0 200 130" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" inner_html={r##"<rect x="48" y="12" width="120" height="78" rx="10" class="fill-muted/50 dark:fill-muted/25" transform="rotate(6 108 51)" /><rect x="36" y="18" width="128" height="82" rx="10" class="fill-background stroke-border" stroke-width="1.5" /><rect x="52" y="38" width="22" height="16" rx="3" class="fill-muted-foreground/15 stroke-muted-foreground/20" stroke-width="1" /><line x1="52" y1="46" x2="74" y2="46" class="stroke-muted-foreground/15" stroke-width="0.8" /><line x1="63" y1="38" x2="63" y2="54" class="stroke-muted-foreground/15" stroke-width="0.8" /><g class="stroke-muted-foreground/20" stroke-width="1.5" fill="none"><path d="M84 42 Q87 46 84 50" stroke-linecap="round" /><path d="M88 40 Q92 46 88 52" stroke-linecap="round" /><path d="M92 38 Q97 46 92 54" stroke-linecap="round" /></g><g class="fill-muted-foreground/20"><circle cx="56" cy="68" r="2" /><circle cx="64" cy="68" r="2" /><circle cx="72" cy="68" r="2" /><circle cx="80" cy="68" r="2" /></g><g class="fill-muted-foreground/15"><circle cx="94" cy="68" r="2" /><circle cx="102" cy="68" r="2" /><circle cx="110" cy="68" r="2" /><circle cx="118" cy="68" r="2" /></g><rect x="52" y="80" width="40" height="3" rx="1.5" class="fill-muted-foreground/12" /><rect x="120" y="80" width="28" height="3" rx="1.5" class="fill-muted-foreground/12" /><circle cx="140" cy="88" r="6" class="fill-muted-foreground/8" /><circle cx="150" cy="88" r="6" class="fill-muted-foreground/12" /><circle cx="26" cy="50" r="3" class="fill-primary/10" /><circle cx="180" cy="40" r="2" class="fill-primary/10" /><path d="M174 70 L178 66 L178 74 Z" class="fill-muted-foreground/10" />"##} />
                    </EmptyMedia>
                    <EmptyTitle>"No payment methods"</EmptyTitle>
                    <EmptyDescription>
                        "Add a payment method to start making transactions securely."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button>"Add payment method"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty19() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <svg width="200" height="120" viewBox="0 0 200 120" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" inner_html={r##"<line x1="100" y1="60" x2="44" y2="30" class="stroke-border" stroke-width="1.5" stroke-dasharray="4 3" /><line x1="100" y1="60" x2="44" y2="90" class="stroke-border" stroke-width="1.5" stroke-dasharray="4 3" /><line x1="100" y1="60" x2="156" y2="30" class="stroke-border" stroke-width="1.5" stroke-dasharray="4 3" /><line x1="100" y1="60" x2="156" y2="90" class="stroke-border" stroke-width="1.5" stroke-dasharray="4 3" /><circle cx="100" cy="60" r="18" class="fill-primary/10 dark:fill-primary/15 stroke-primary/40" stroke-width="1.5" /><circle cx="100" cy="60" r="6" class="fill-primary/30" /><circle cx="100" cy="60" r="2.5" class="fill-primary" /><circle cx="44" cy="30" r="14" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" /><rect x="37" y="26" width="14" height="3" rx="1.5" class="fill-muted-foreground/20" /><rect x="40" y="32" width="8" height="2" rx="1" class="fill-muted-foreground/12" /><circle cx="44" cy="90" r="14" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" /><rect x="37" y="86" width="14" height="3" rx="1.5" class="fill-muted-foreground/20" /><rect x="40" y="92" width="8" height="2" rx="1" class="fill-muted-foreground/12" /><circle cx="156" cy="30" r="14" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" /><rect x="149" y="26" width="14" height="3" rx="1.5" class="fill-muted-foreground/20" /><rect x="152" y="32" width="8" height="2" rx="1" class="fill-muted-foreground/12" /><circle cx="156" cy="90" r="14" class="fill-muted dark:fill-muted/60 stroke-border" stroke-width="1.5" /><rect x="149" y="86" width="14" height="3" rx="1.5" class="fill-muted-foreground/20" /><rect x="152" y="92" width="8" height="2" rx="1" class="fill-muted-foreground/12" /><circle cx="72" cy="40" r="2" class="fill-primary/15" /><circle cx="128" cy="80" r="2" class="fill-primary/15" /><circle cx="72" cy="80" r="1.5" class="fill-muted-foreground/10" /><circle cx="128" cy="40" r="1.5" class="fill-muted-foreground/10" />"##} />
                    </EmptyMedia>
                    <EmptyTitle>"No integrations"</EmptyTitle>
                    <EmptyDescription>
                        "Connect your tools and services to streamline your workflow."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <div class="flex gap-2">
                        <Button>"Browse integrations"</Button>
                        <Button variant=ButtonVariant::Outline>"Learn more"</Button>
                    </div>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CEmpty20() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-12">
                <EmptyHeader>
                    <EmptyMedia>
                        <svg width="160" height="140" viewBox="0 0 160 140" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" inner_html={r##"<rect x="24" y="28" width="112" height="96" rx="10" class="fill-background stroke-border" stroke-width="1.5" /><rect x="24" y="28" width="112" height="24" rx="10" class="fill-muted dark:fill-muted/60" /><rect x="24" y="42" width="112" height="10" class="fill-muted dark:fill-muted/60" /><line x1="56" y1="20" x2="56" y2="36" class="stroke-muted-foreground/30" stroke-width="3" stroke-linecap="round" /><line x1="104" y1="20" x2="104" y2="36" class="stroke-muted-foreground/30" stroke-width="3" stroke-linecap="round" /><circle cx="48" cy="68" r="4" class="fill-muted-foreground/10" /><circle cx="68" cy="68" r="4" class="fill-muted-foreground/10" /><circle cx="88" cy="68" r="4" class="fill-muted-foreground/10" /><circle cx="108" cy="68" r="4" class="fill-muted-foreground/10" /><circle cx="48" cy="86" r="4" class="fill-muted-foreground/10" /><circle cx="68" cy="86" r="4" class="fill-muted-foreground/10" /><circle cx="88" cy="86" r="4" class="fill-primary/25" /><circle cx="88" cy="86" r="2" class="fill-primary" /><circle cx="108" cy="86" r="4" class="fill-muted-foreground/10" /><circle cx="48" cy="104" r="4" class="fill-muted-foreground/10" /><circle cx="68" cy="104" r="4" class="fill-muted-foreground/10" /><circle cx="88" cy="104" r="4" class="fill-muted-foreground/10" /><circle cx="108" cy="104" r="4" class="fill-muted-foreground/10" /><circle cx="14" cy="70" r="2" class="fill-muted-foreground/10" /><circle cx="148" cy="56" r="2.5" class="fill-primary/10" /><circle cx="146" cy="100" r="1.5" class="fill-muted-foreground/8" />"##} />
                    </EmptyMedia>
                    <EmptyTitle>"No upcoming events"</EmptyTitle>
                    <EmptyDescription>
                        "Your schedule is clear. Create an event to get started."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button>"Create event"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
