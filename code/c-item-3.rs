use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CItem3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                        <AvatarFallback>"AJ"</AvatarFallback>
                    </Avatar>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Alex Johnson"</ItemTitle>
                    <ItemDescription>"Senior Software Engineer"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Follow"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Sarah Chen"</ItemTitle>
                    <ItemDescription>"Product Designer"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=ButtonSize::Sm>"Following"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
