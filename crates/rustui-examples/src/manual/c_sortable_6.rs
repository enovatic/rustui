use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy)]
struct NavItem {
    id: &'static str,
    label: &'static str,
    icon: IconData,
    count: Option<u32>,
}

const NAV_ITEMS: [NavItem; 6] = [
    NavItem { id: "1", label: "Dashboard", icon: lucide::LAYOUT_DASHBOARD_ICON, count: None },
    NavItem { id: "2", label: "Inbox", icon: lucide::INBOX_ICON, count: Some(5) },
    NavItem { id: "3", label: "Projects", icon: lucide::FOLDER_ICON, count: Some(12) },
    NavItem { id: "4", label: "Calendar", icon: lucide::CALENDAR_ICON, count: None },
    NavItem { id: "5", label: "Analytics", icon: lucide::BAR_CHART3_ICON, count: None },
    NavItem { id: "6", label: "Settings", icon: lucide::SETTINGS_ICON, count: None },
];

#[component]
pub fn CSortable6() -> impl IntoView {
    let items = RwSignal::new(NAV_ITEMS.to_vec());
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Frame spacing=FrameSpacing::Xs>
                <FrameHeader>
                    <FrameTitle>"Navigation"</FrameTitle>
                </FrameHeader>
                <FramePanel class="p-2!">
                    <Sortable
                        value=items
                        on_value_change=move |next| items.set(next)
                        get_item_value=|item: &NavItem| item.id.to_string()
                        class="space-y-0.5"
                    >
                        <For each=move || items.get() key=|item| item.id let:item>
                            <SortableItem value=item.id>
                                <div class="hover:bg-accent flex items-center gap-1.5 rounded-md px-2 py-1.5 transition-colors">
                                    <SortableItemHandle class="text-muted-foreground hover:text-foreground opacity-0 transition-opacity group-hover:opacity-100 [div:hover>&]:opacity-100">
                                        <Icon icon=lucide::GRIP_VERTICAL_ICON class="size-3.5" />
                                    </SortableItemHandle>
                                    <Icon icon=item.icon class="text-muted-foreground size-4" />
                                    <span class="flex-1 text-sm">{item.label}</span>
                                    {item
                                        .count
                                        .map(|count| {
                                            view! {
                                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm class="rounded-full">
                                                    {count}
                                                </Badge>
                                            }
                                        })}
                                </div>
                            </SortableItem>
                        </For>
                    </Sortable>
                </FramePanel>
            </Frame>
        </div>
    }
}
