use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CItem5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Sarah Chen"</ItemTitle>
                        <ItemDescription>"Team Lead"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Online"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Alex Johnson"</ItemTitle>
                        <ItemDescription>"Developer"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Away"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                            <AvatarFallback>"DK"</AvatarFallback>
                        </Avatar>
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"David Kim"</ItemTitle>
                        <ItemDescription>"Designer"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Offline"</Badge>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}
