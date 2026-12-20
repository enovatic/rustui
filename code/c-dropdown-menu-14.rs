use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

const STATUSES: [(&str, &str); 4] =
    [("Available", "bg-green-500"), ("Away", "bg-amber-500"), ("Busy", "bg-red-500"), ("Offline", "bg-gray-400")];

#[component]
pub fn CDropdownMenu14() -> impl IntoView {
    let status = RwSignal::new(0);
    let theme = RwSignal::new("light".to_string());
    let tab = |(value, icon): (&'static str, IconData)| {
        view! {
            <TabsTrigger value=value class="h-6 flex-1">
                <Icon icon=icon class="size-4" />
            </TabsTrigger>
        }
    };
    let count = |icon: IconData, label: &'static str, total: &'static str| {
        view! {
            <DropdownMenuItem class="justify-between">
                <span class="flex items-center gap-2">
                    <Icon icon=icon />
                    {label}
                </span>
                <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm class="ml-auto">{total}</Badge>
            </DropdownMenuItem>
        }
    };
    let choice = move |(index, (label, color)): (usize, (&'static str, &'static str))| {
        view! {
            <DropdownMenuItem on:click=move |_| status.set(index) class="justify-between">
                <span class="flex items-center gap-2">
                    <span class=format!("size-2 rounded-full {color}")></span>
                    {label}
                </span>
                {move || (status.get() == index).then(|| view! {
                    <Icon icon=lucide::CHECK_ICON class="text-muted-foreground size-4" />
                })}
            </DropdownMenuItem>
        }
    };
    let avatar = |size: &'static str| {
        view! {
            <Avatar class=size>
                <AvatarImage src="https://github.com/shadcn.png" />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
        }
    };
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-40")>
                    {avatar("size-4")}
                    <span class="text-sm font-medium">"shadcn"</span>
                    <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="ml-auto opacity-60" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-60" align=Align::Start side_offset=8.0>
                    <div class="flex items-center gap-3 px-1 pt-1.5">
                        {avatar("size-8")}
                        <div class="flex flex-col">
                            <span class="text-foreground text-sm font-medium">"shadcn"</span>
                            <span class="text-muted-foreground text-xs">"ui@shadcn.com"</span>
                        </div>
                    </div>
                    <div class="py-2.5">
                        <Tabs value=theme on_value_change=move |next| theme.set(next)>
                            <TabsList class="w-full">
                                {[("light", lucide::SUN_ICON), ("dark", lucide::MOON_ICON), ("system", lucide::MONITOR_ICON)]
                                    .map(tab)
                                    .collect_view()}
                            </TabsList>
                        </Tabs>
                    </div>
                    <DropdownMenuGroup>
                        {count(lucide::BUILDING_ICON, "Your Companies", "12")}
                        {count(lucide::PHONE_ICON, "Your Numbers", "2")}
                    </DropdownMenuGroup>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>
                            <span class="flex items-center gap-2">
                                <span class=move || cn!("rounded-full mx-1.25 size-2", STATUSES[status.get()].1)></span>
                                {move || STATUSES[status.get()].0}
                            </span>
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent class="w-40">
                            {STATUSES.into_iter().enumerate().map(choice).collect_view()}
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SETTINGS_ICON />
                            "Settings"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::LIFE_BUOY_ICON />
                            "Help Center"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::LOG_OUT_ICON />
                        "Logout"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
