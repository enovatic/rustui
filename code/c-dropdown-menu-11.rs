use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("relative")>
                    <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
                    <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm class="absolute -top-1.5 -right-2 rounded-full px-1" attr:aria-hidden="true">
                        "8"
                    </Badge>
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-80" align=Align::End side_offset=8.0>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel class="flex items-center justify-between">
                            <span>"Notifications"</span>
                            <button class="text-foreground text-xs font-normal underline-offset-2 hover:underline">
                                "Mark all as read"
                            </button>
                        </DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem class="flex items-start gap-2 py-1">
                                <Avatar class="mt-0.5 size-6 shrink-0">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-1 flex-col gap-px">
                                    <p class="leading-snug">
                                        <span class="font-medium">"Sarah"</span>
                                        " "
                                        <span class="text-muted-foreground">"commented on"</span>
                                        " "
                                        <span class="font-medium">"Design System v2"</span>
                                    </p>
                                    <span class="text-muted-foreground">"2 min ago"</span>
                                </div>
                            </DropdownMenuItem>
                            <DropdownMenuItem class="flex items-start gap-2 py-1">
                                <Avatar class="mt-0.5 size-6 shrink-0">
                                    <AvatarImage src="https://images.unsplash.com/photo-1507003211169-0a1dd7228f2d?w=96&h=96&dpr=2&q=80" alt="James Wilson" />
                                    <AvatarFallback>"JW"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-1 flex-col gap-px">
                                    <p class="leading-snug">
                                        <span class="font-medium">"James Wilson"</span>
                                        " "
                                        <span class="text-muted-foreground">"shared"</span>
                                        " "
                                        <span class="font-medium">"Q4 Report"</span>
                                    </p>
                                    <span class="text-muted-foreground">"1 hour ago"</span>
                                </div>
                                <span class="bg-primary mt-2 size-1.5 shrink-0 rounded-full" />
                            </DropdownMenuItem>
                            <DropdownMenuItem class="flex items-start gap-2 py-1">
                                <Avatar class="mt-0.5 size-6 shrink-0">
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Davis" />
                                    <AvatarFallback>"ED"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-1 flex-col gap-px">
                                    <p class="leading-snug">
                                        <span class="font-medium">"Emily Davis"</span>
                                        " "
                                        <span class="text-muted-foreground">"invited you to"</span>
                                        " "
                                        <span class="font-medium">"Project Alpha"</span>
                                    </p>
                                    <span class="text-muted-foreground">"3 hours ago"</span>
                                </div>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem class="justify-center">"View all notifications"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
