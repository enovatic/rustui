use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem10() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-3">
            <Item variant=ItemVariant::Outline>
                <ItemHeader>
                    <div class="flex items-center gap-2">
                        <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-3.5" attr:aria-hidden="true" />
                        <span class="text-muted-foreground text-xs">"Project"</span>
                    </div>
                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"In Progress"</Badge>
                </ItemHeader>
                <ItemContent>
                    <ItemTitle>"Website Redesign"</ItemTitle>
                    <ItemDescription>
                        "Complete overhaul of the marketing site with a focus on conversion optimization and modern design patterns."
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Open"</Button>
                </ItemActions>
                <ItemFooter>
                    <AvatarGroup>
                        <Avatar size=AvatarSize::Sm>
                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="SC" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <Avatar size=AvatarSize::Sm>
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="AJ" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                        <Avatar size=AvatarSize::Sm>
                            <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="EP" />
                            <AvatarFallback>"EP"</AvatarFallback>
                        </Avatar>
                    </AvatarGroup>
                    <div class="flex items-center gap-2">
                        <Progress value=65.0 class="w-20" />
                        <span class="text-muted-foreground text-xs">"65%"</span>
                    </div>
                </ItemFooter>
            </Item>
        </div>
    }
}
