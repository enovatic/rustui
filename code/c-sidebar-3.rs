use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy)]
struct Section {
    label: &'static str,
    pages: &'static [Page],
}

#[derive(Clone, Copy)]
struct Page {
    id: &'static str,
    label: &'static str,
    children: &'static [&'static str],
}

const CURRENT: &str = "Anatomy";

const SECTIONS: [Section; 3] = [
    Section {
        label: "Getting started",
        pages: &[
            Page { id: "install", label: "Installation", children: &[] },
            Page { id: "structure", label: "Project structure", children: &[] },
            Page { id: "theming", label: "Theming", children: &[] },
        ],
    },
    Section {
        label: "Components",
        pages: &[
            Page { id: "sidebar", label: "Sidebar", children: &["Anatomy", "Collapsing", "Sub-menus"] },
            Page { id: "data-grid", label: "Data grid", children: &["Columns", "Row selection", "Virtualisation"] },
            Page { id: "filters", label: "Filters", children: &["Operators", "Async options"] },
            Page { id: "calendar", label: "Calendar", children: &[] },
        ],
    },
    Section {
        label: "API reference",
        pages: &[
            Page { id: "provider", label: "Provider props", children: &["Open state", "Widths"] },
            Page { id: "hooks", label: "Hooks", children: &["useSidebar"] },
            Page { id: "tokens", label: "CSS variables", children: &[] },
        ],
    },
];

fn matches(label: &str, query: &str) -> bool {
    label.to_lowercase().contains(query)
}

/// A page that matches keeps all of its children. One that does not survives only through the children that do.
fn children_found(page: Page, query: &str) -> Vec<&'static str> {
    let all = matches(page.label, query);
    page.children.iter().copied().filter(|child| all || matches(child, query)).collect()
}

fn is_found(page: Page, query: &str) -> bool {
    matches(page.label, query) || !children_found(page, query).is_empty()
}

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

#[component]
fn Chevron(#[prop(into)] open: Signal<bool>) -> impl IntoView {
    let class = move || {
        let turn = if open.get() { "rotate-90" } else { "" };
        cn!("ml-auto size-4 shrink-0 opacity-60 transition-transform duration-200", turn).to_string()
    };
    view! { <Icon icon=lucide::CHEVRON_RIGHT_ICON class=Signal::derive(class) /> }
}

#[component]
fn SubPages(id: String, children: Signal<Vec<&'static str>>) -> impl IntoView {
    view! {
        <SidebarMenuSub attr:id=id>
            <For
                each=move || children.get()
                key=|label| *label
                children=|label| {
                    view! {
                        <SidebarMenuSubItem>
                            <SidebarMenuSubButton render=As::a().attr("href", "#") is_active=label == CURRENT>
                                <span>{label}</span>
                            </SidebarMenuSubButton>
                        </SidebarMenuSubItem>
                    }
                }
            />
        </SidebarMenuSub>
    }
}

/// A page, with its sub-pages under it when it has some. The branch of the current page starts open.
#[component]
fn DocsPage(page: Page, query: Signal<String>) -> impl IntoView {
    if page.children.is_empty() {
        return view! {
            <SidebarMenuItem>
                <SidebarMenuButton render=As::a().attr("href", "#")>
                    <span>{page.label}</span>
                </SidebarMenuButton>
            </SidebarMenuItem>
        }
        .into_any();
    }
    let open = RwSignal::new(page.children.contains(&CURRENT));
    let expanded = Memo::new(move |_| !query.read().is_empty() || open.get());
    let found = Signal::derive(move || children_found(page, &query.read()));
    let id = format!("docs-sub-{}", page.id);
    let controls = id.clone();
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton
                attr:r#type="button"
                attr:aria-expanded=move || expanded.get().to_string()
                attr:aria-controls=controls
                on:click=move |_| open.update(|open| *open = !*open)
            >
                <span class="min-w-0 flex-1 truncate">{page.label}</span>
                <Chevron open=expanded />
            </SidebarMenuButton>
            {move || expanded.get().then(|| view! { <SubPages id=id.clone() children=found /> })}
        </SidebarMenuItem>
    }
    .into_any()
}

/// Opens from its own label. A query opens every section it leaves, so that no match hides under a closed heading.
#[component]
fn DocsSection(section: Section, query: Signal<String>) -> impl IntoView {
    let open = RwSignal::new(section.pages.iter().any(|page| page.children.contains(&CURRENT)));
    let expanded = Memo::new(move |_| !query.read().is_empty() || open.get());
    let label = sidebar_group_label_as()
        .with_class("hover:bg-sidebar-accent hover:text-sidebar-accent-foreground w-full".to_string());
    view! {
        <Collapsible open=expanded on_open_change=move |value: bool| open.set(value)>
            <SidebarGroup>
                <CollapsibleTrigger render=label>
                    <span class="min-w-0 flex-1 truncate text-start">{section.label}</span>
                    <Chevron open=expanded />
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <SidebarGroupContent>
                        <SidebarMenu>
                            <For
                                each=move || section.pages.iter().copied().filter(move |page| is_found(*page, &query.read()))
                                key=|page| page.id
                                children=move |page| view! { <DocsPage page=page query=query /> }
                            />
                        </SidebarMenu>
                    </SidebarGroupContent>
                </CollapsibleContent>
            </SidebarGroup>
        </Collapsible>
    }
}

#[component]
pub fn CSidebar3() -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let query = Signal::derive(move || typed.read().trim().to_lowercase());
    let visible = move || {
        let query = query.get();
        SECTIONS.into_iter().filter(move |section| section.pages.iter().any(|page| is_found(*page, &query)))
    };
    view! {
        <SidebarProvider class="h-dvh min-h-0 w-full overflow-hidden">
            // Never collapses, at any width: a trigger would have nothing to toggle.
            <Sidebar collapsible=SidebarCollapsible::None>
                <SidebarHeader>
                    <div class="flex items-center gap-2">
                        <BrandMark />
                        <span class="truncate text-sm font-medium">"ReUI Docs"</span>
                        <span class="text-sidebar-foreground/70 ml-auto shrink-0 text-xs">"v2.8"</span>
                    </div>
                    <label for="docs-search" class="sr-only">
                        "Search the documentation"
                    </label>
                    <SidebarInput
                        attr:id="docs-search"
                        attr:placeholder="Search docs"
                        attr:value=move || typed.get()
                        prop:value=move || typed.get()
                        on:input=move |ev| typed.set(event_target_value(&ev))
                    />
                </SidebarHeader>
                <SidebarContent attr:role="navigation" attr:aria-label="Documentation">
                    <For
                        each=visible
                        key=|section| section.label
                        children=move |section| view! { <DocsSection section=section query=query /> }
                    />
                    {move || {
                        (visible().next().is_none())
                            .then(|| {
                                view! {
                                    <p class="text-sidebar-foreground/70 px-4 py-6 text-center text-xs">
                                        "No pages match" " " <span class="text-sidebar-foreground">{typed.get()}</span> "."
                                    </p>
                                }
                            })
                    }}
                </SidebarContent>
            </Sidebar>
            <SidebarInset class="min-w-0 overflow-auto">
                <article class="mx-auto w-full max-w-2xl px-6 py-6">
                    <h1 class="text-xl font-semibold tracking-tight">"Sidebar anatomy"</h1>
                    <p class="text-muted-foreground mt-2 text-sm">
                        "A sidebar is a provider, a panel and the inset beside it. The provider owns the open state and the widths, the panel owns the navigation, and the inset is the page the reader came for."
                    </p>
                    <h2 class="mt-6 text-base font-medium">"Where the parts go"</h2>
                    <p class="text-muted-foreground mt-2 text-sm">
                        "Header and footer are pinned; only the content between them scrolls. Groups carry the labels, menus carry the rows, and a sub-menu nests one level under the row that owns it."
                    </p>
                    <p class="text-muted-foreground mt-2 text-sm">
                        "Keep the panel to one job. A tree that needs three levels of indentation usually wants a page of its own."
                    </p>
                    <ul class="text-muted-foreground mt-4 flex list-disc flex-col gap-1.5 ps-5 text-sm">
                        <li>"One landmark per panel, labelled for screen readers."</li>
                        <li>"Every disclosure reports aria-expanded and what it controls."</li>
                        <li>"The current page is marked once, at the deepest level."</li>
                    </ul>
                </article>
            </SidebarInset>
        </SidebarProvider>
    }
}
