//! Pendants des cas de `tools/parity/fixtures`, pour des usages qu'aucun exemple d'origine ne couvre.
use leptos::prelude::*;
use rustui::*;

type Case = (&'static str, fn() -> AnyView);

pub static FIXTURES: &[Case] = &[
    ("x-navigation-menu-1", navigation_menu_1),
    ("x-navigation-menu-2", navigation_menu_2),
    ("x-drawer-1", drawer_1),
    ("x-drawer-2", drawer_2),
    ("x-drawer-3", drawer_3),
];

fn navigation_menu_1() -> AnyView {
    let link = || As::a().attr("href", "#");
    view! {
        <div class="flex items-center justify-center">
            <Button>"Before"</Button>
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-80">
                                <li><NavigationMenuLink render=link()>"Introduction"</NavigationMenuLink></li>
                                <li>
                                    <NavigationMenuLink render=link() active=true close_on_click=true>"Installation"</NavigationMenuLink>
                                </li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Components"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <div class="w-[500px]">
                                <ul class="grid grid-cols-2 gap-1">
                                    <li><NavigationMenuLink render=link()>"Dialog"</NavigationMenuLink></li>
                                    <li><NavigationMenuLink render=link()>"Popover"</NavigationMenuLink></li>
                                    <li><NavigationMenuLink render=link()>"Select"</NavigationMenuLink></li>
                                    <li><NavigationMenuLink render=link()>"Tooltip"</NavigationMenuLink></li>
                                </ul>
                                <Button class="w-full">"Learn more"</Button>
                            </div>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuLink render=link() class=navigation_menu_trigger_style()>"Documentation"</NavigationMenuLink>
                    </NavigationMenuItem>
                    <NavigationMenuItem value="status">
                        <NavigationMenuTrigger>"Status"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[200px] gap-2">
                                <li><NavigationMenuLink render=link()>"Backlog"</NavigationMenuLink></li>
                            </ul>
                        </NavigationMenuContent>
                        <NavigationMenuIndicator />
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
            <Button>"After"</Button>
        </div>
    }
    .into_any()
}

fn navigation_menu_2() -> AnyView {
    let link = || As::a().attr("href", "#");
    view! {
        <div class="flex items-center justify-center">
            <NavigationMenu orientation=Orientation::Vertical default_value="two" align=Align::Center>
                <NavigationMenuList class="flex-col">
                    <NavigationMenuItem value="one">
                        <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-80">
                                <li><NavigationMenuLink render=link()>"Introduction"</NavigationMenuLink></li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem value="two">
                        <NavigationMenuTrigger>"Status"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[200px] gap-2">
                                <li><NavigationMenuLink render=link()>"Backlog"</NavigationMenuLink></li>
                                <li><NavigationMenuLink render=link()>"Done"</NavigationMenuLink></li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem value="three">
                        <NavigationMenuTrigger disabled=true>"Components"</NavigationMenuTrigger>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
        </div>
    }
    .into_any()
}

fn drawer_1() -> AnyView {
    let drawer = |sequential: bool| {
        let points = vec!["148px".into(), 0.5.into(), 1.0.into()];
        view! {
            <Drawer show_swipe_handle=true snap_points=points snap_to_sequential_points=sequential>
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Open"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Invoices"</DrawerTitle>
                        <DrawerDescription>"Three invoices are waiting."</DrawerDescription>
                    </DrawerHeader>
                    <DrawerFooter>
                        <DrawerClose render=button_as(ButtonVariant::Default, ButtonSize::Default)>"Done"</DrawerClose>
                    </DrawerFooter>
                </DrawerContent>
            </Drawer>
        }
    };
    view! { <div class="flex items-center justify-center gap-2">{drawer(false)} {drawer(true)}</div> }.into_any()
}

fn drawer_2() -> AnyView {
    view! {
        <div class="flex items-center justify-center gap-2">
            <Drawer show_swipe_handle=true>
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Account"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Account"</DrawerTitle>
                        <DrawerDescription>"Sign-in and billing."</DrawerDescription>
                    </DrawerHeader>
                    <div class="h-60 p-4">
                        <Drawer show_swipe_handle=true>
                            <DrawerTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default)>"Billing"</DrawerTrigger>
                            <DrawerContent>
                                <DrawerHeader>
                                    <DrawerTitle>"Billing"</DrawerTitle>
                                    <DrawerDescription>"Paid by card."</DrawerDescription>
                                </DrawerHeader>
                                <div class="h-40 p-4"><Button>"Change card"</Button></div>
                            </DrawerContent>
                        </Drawer>
                    </div>
                </DrawerContent>
            </Drawer>
            <Drawer show_swipe_handle=true modal=false swipe_direction=SwipeDirection::Right>
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Filters"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Filters"</DrawerTitle>
                        <DrawerDescription>"Two filters are active."</DrawerDescription>
                    </DrawerHeader>
                </DrawerContent>
            </Drawer>
        </div>
    }
    .into_any()
}

fn drawer_3() -> AnyView {
    let open = RwSignal::new(false);
    let points = vec![0.3.into(), 1.0.into()];
    view! {
        <div class="flex items-center justify-center gap-2">
            <Drawer
                show_swipe_handle=true
                swipe_direction=SwipeDirection::Up
                open=open
                on_open_change=move |next| if next { open.set(true) }
                snap_points=points
                default_snap_point=1.0
                disable_pointer_dismissal=true
            >
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Open"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Locked"</DrawerTitle>
                        <DrawerDescription>"Nothing closes this one."</DrawerDescription>
                    </DrawerHeader>
                </DrawerContent>
            </Drawer>
        </div>
    }
    .into_any()
}
