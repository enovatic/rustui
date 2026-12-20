use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

enum Node {
    File(&'static str),
    Folder(&'static str, &'static [Node]),
}
use Node::{File, Folder};

static FILE_TREE: [Node; 5] = [
    Folder(
        "components",
        &[Folder("ui", &[File("button.tsx"), File("card.tsx"), File("dialog.tsx")]), File("login-form.tsx")],
    ),
    Folder("lib", &[File("utils.ts"), File("api.ts")]),
    Folder("hooks", &[File("use-debounce.ts"), File("use-local-storage.ts")]),
    File("app.tsx"),
    File("package.json"),
];

#[component]
fn TreeItem(node: &'static Node, #[prop(optional)] level: usize, selected: RwSignal<Option<&'static str>>) -> AnyView {
    match node {
        Folder(name, items) => {
            let trigger = item_as(ItemVariant::Default, ItemSize::Xs)
                .with_class("hover:bg-accent aria-expanded:bg-accent cursor-pointer py-1.5 focus-visible:ring-inset")
                .attr("style", format!("padding-left:{}px", level * 12 + 8));
            let child = move |node| view! { <TreeItem node=node level=level + 1 selected=selected /> };
            view! {
                <Collapsible>
                    <CollapsibleTrigger render=trigger>
                        <ItemMedia variant=ItemMediaVariant::Icon>
                            <Icon
                                icon=lucide::CHEVRON_RIGHT_ICON
                                class="text-muted-foreground size-3 transition-transform in-aria-expanded:rotate-90"
                            />
                            <Icon
                                icon=lucide::FOLDER_ICON
                                class="text-muted-foreground group-hover/item:text-foreground size-3.5"
                            />
                        </ItemMedia>
                        <ItemTitle class="text-sm">{*name}</ItemTitle>
                    </CollapsibleTrigger>
                    <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                        <div class="flex flex-col gap-0.5 ps-1.5 pt-0.5">{items.iter().map(child).collect_view()}</div>
                    </CollapsibleContent>
                </Collapsible>
            }
            .into_any()
        }
        File(name) => view! {
            <Item
                class="group/item hover:bg-accent data-[active=true]:bg-accent cursor-pointer py-1.5"
                attr:data-active=move || (selected.get() == Some(name)).to_string()
                attr:style=format!("padding-left:{}px", level * 12 + 9)
                on:click=move |_| selected.set(Some(name))
            >
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon
                        icon=lucide::FILE_ICON
                        class="text-muted-foreground group-hover/item:text-foreground group-data-[active=true]/item:text-foreground size-4"
                    />
                </ItemMedia>
                <ItemTitle class="text-secondary-foreground group-hover/item:text-foreground group-data-[active=true]/item:text-foreground text-sm">
                    {*name}
                </ItemTitle>
                <ItemActions class="-mr-2 ml-auto gap-0 opacity-0 transition-opacity group-hover/item:opacity-100 group-data-[active=true]/item:opacity-100">
                    <Button size=ButtonSize::IconXs variant=ButtonVariant::Ghost>
                        <Icon icon=lucide::DOWNLOAD_ICON />
                    </Button>
                    <Button size=ButtonSize::IconXs variant=ButtonVariant::Ghost>
                        <Icon icon=lucide::TRASH_ICON />
                    </Button>
                </ItemActions>
            </Item>
        }
        .into_any(),
    }
}

#[component]
pub fn CCollapsible10() -> impl IntoView {
    let selected = RwSignal::new(None);
    let node = move |node| view! { <TreeItem node=node selected=selected /> };
    view! {
        <div class="min-h-64 w-72">
            <Card size=CardSize::Sm class="gap-1 p-1">
                <CardHeader class="p-0">
                    <Tabs default_value="explorer">
                        <TabsList class="bg-accent h-8 w-full p-1">
                            <TabsTrigger value="explorer" class="text-xs">
                                "Explorer"
                            </TabsTrigger>
                            <TabsTrigger value="outline" class="text-xs">
                                "Outline"
                            </TabsTrigger>
                        </TabsList>
                    </Tabs>
                </CardHeader>
                <CardContent class="p-0">
                    <div class="flex flex-col gap-0.5">{FILE_TREE.iter().map(node).collect_view()}</div>
                </CardContent>
            </Card>
        </div>
    }
}
