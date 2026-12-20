use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

struct NavItem {
    name: &'static str,
    icon: IconData,
    items: &'static [NavItem],
}

const fn page(name: &'static str, icon: IconData) -> NavItem {
    NavItem { name, icon, items: &[] }
}

static NAV_ITEMS: [NavItem; 5] = [
    NavItem {
        name: "Dashboard",
        icon: lucide::LAYOUT_DASHBOARD_ICON,
        items: &[
            NavItem {
                name: "Analytics",
                icon: lucide::CHART_BAR_ICON,
                items: &[page("Real-time", lucide::FILE_TEXT_ICON), page("Historical", lucide::FILE_TEXT_ICON)],
            },
            page("Reports", lucide::MESSAGE_SQUARE_ICON),
        ],
    },
    NavItem {
        name: "Team",
        icon: lucide::USER_ICON,
        items: &[page("Members", lucide::USER_ICON), page("Permissions", lucide::SHIELD_ICON)],
    },
    page("Billing", lucide::CREDIT_CARD_ICON),
    page("Settings", lucide::SETTINGS_ICON),
    page("Notifications", lucide::BELL_ICON),
];

#[component]
fn NavMenuItem(item: &'static NavItem, #[prop(optional)] level: usize, selected: RwSignal<&'static str>) -> AnyView {
    let indent = format!("padding-left:{}px", level * 12 + 8);
    if item.items.is_empty() {
        return view! {
            <Item
                size=ItemSize::Xs
                class="hover:bg-accent data-[active=true]:bg-accent data-[active=true]:text-foreground group/item cursor-pointer py-1.25"
                attr:data-active=move || (selected.get() == item.name).to_string()
                attr:style=indent
                on:click=move |_| selected.set(item.name)
            >
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <div class="text-muted-foreground group-hover/item:text-foreground group-data-[active=true]/item:text-foreground size-3.5">
                        <Icon icon=item.icon />
                    </div>
                </ItemMedia>
                <ItemTitle class="text-sm">{item.name}</ItemTitle>
            </Item>
        }
        .into_any();
    }
    let trigger = item_as(ItemVariant::Default, ItemSize::Xs)
        .with_class(
            "hover:bg-accent aria-expanded:bg-accent group/item cursor-pointer py-1.25 focus-visible:ring-inset",
        )
        .attr("style", indent);
    let child = move |item| view! { <NavMenuItem item=item level=level + 1 selected=selected /> };
    view! {
        <Collapsible>
            <CollapsibleTrigger render=trigger>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <div class="text-muted-foreground group-hover/item:text-foreground size-3.5">
                        <Icon icon=item.icon />
                    </div>
                </ItemMedia>
                <ItemTitle class="text-sm in-aria-expanded:font-semibold">{item.name}</ItemTitle>
                <Icon
                    icon=lucide::CHEVRON_RIGHT_ICON
                    class="text-muted-foreground ml-auto size-4 transition-transform in-aria-expanded:rotate-90"
                />
            </CollapsibleTrigger>
            <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                <div class="flex flex-col gap-0.5 pt-0.5">{item.items.iter().map(child).collect_view()}</div>
            </CollapsibleContent>
        </Collapsible>
    }
    .into_any()
}

#[component]
pub fn CCollapsible9() -> impl IntoView {
    let selected = RwSignal::new("Real-time");
    let item = move |item| view! { <NavMenuItem item=item selected=selected /> };
    view! {
        <div class="min-h-64 w-full max-w-56">
            <Card class="p-0">
                <CardContent class="p-1">
                    <div class="flex flex-col gap-0.5">{NAV_ITEMS.iter().map(item).collect_view()}</div>
                </CardContent>
            </Card>
        </div>
    }
}
