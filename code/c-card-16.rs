use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard16() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm p-0">
            <CardContent class="p-0">
                <div class="flex items-center justify-between border-b px-3 py-2">
                    <Badge variant=BadgeVariant::Secondary>
                        <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                        "Live"
                    </Badge>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("text-muted-foreground").attr("aria-label", "More options")>
                            <Icon icon=lucide::MORE_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent class="w-32" align=Align::End>
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                <DropdownMenuItem>"Copy link"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
                <div class="space-y-3 p-4">
                    <div class="flex items-start justify-between gap-2">
                        <h3 class="text-sm leading-tight font-medium">"Integration name"</h3>
                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Installed"</Badge>
                    </div>
                    <p class="text-muted-foreground text-sm">
                        "Short description of the integration and what it does in one line."
                    </p>
                    <AvatarGroup>
                        <Avatar class="size-6">
                            <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="User 1" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <Avatar class="size-6">
                            <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="User 2" />
                            <AvatarFallback>"MR"</AvatarFallback>
                        </Avatar>
                        <Avatar class="size-6">
                            <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="User 3" />
                            <AvatarFallback>"EW"</AvatarFallback>
                        </Avatar>
                        <AvatarGroupCount class="size-6 border text-[10px]">"+3"</AvatarGroupCount>
                    </AvatarGroup>
                </div>
                <div class="border-t p-3">
                    <Button variant=ButtonVariant::Outline class="w-full">"Open"</Button>
                </div>
            </CardContent>
        </Card>
    }
}
