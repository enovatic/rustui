use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CItem12() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar size=AvatarSize::Sm>
                                <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback>"SC"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Sarah Chen"</ItemTitle>
                            <ItemDescription>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Xs class="mr-1 align-text-top">
                                    "deployed"
                                </Badge>
                                "v2.4.1 to production"
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <span class="text-muted-foreground text-xs whitespace-nowrap">"5 min ago"</span>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar size=AvatarSize::Sm>
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                <AvatarFallback>"MJ"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Marcus Johnson"</ItemTitle>
                            <ItemDescription>
                                <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs class="mr-1 align-text-top">
                                    "merged"
                                </Badge>
                                "feat/dark-mode into main"
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <span class="text-muted-foreground text-xs whitespace-nowrap">"32 min ago"</span>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar size=AvatarSize::Sm>
                                <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                <AvatarFallback>"EP"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Emily Park"</ItemTitle>
                            <ItemDescription>
                                <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Xs class="mr-1 align-text-top">
                                    "opened"
                                </Badge>
                                "issue #284: Fix mobile nav"
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <span class="text-muted-foreground text-xs whitespace-nowrap">"1 hour ago"</span>
                        </ItemActions>
                    </Item>
                </div>
            </ItemGroup>
        </div>
    }
}
