use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem9() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar>
                                <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback>"SC"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Sarah Chen"</ItemTitle>
                            <ItemDescription>"sarah@example.com"</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Admin"</Badge>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("ml-1 size-7")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Actions"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Change Role"</DropdownMenuItem>
                                    <DropdownMenuItem>"View Profile"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Remove"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar>
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback>"AJ"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Alex Johnson"</ItemTitle>
                            <ItemDescription>"alex@example.com"</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Editor"</Badge>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("ml-1 size-7")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Actions"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Change Role"</DropdownMenuItem>
                                    <DropdownMenuItem>"View Profile"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Remove"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar>
                                <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                <AvatarFallback>"EP"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Emily Park"</ItemTitle>
                            <ItemDescription>"emily@example.com"</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Viewer"</Badge>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("ml-1 size-7")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Actions"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Change Role"</DropdownMenuItem>
                                    <DropdownMenuItem>"View Profile"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Remove"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Item>
                </div>
            </ItemGroup>
        </div>
    }
}
