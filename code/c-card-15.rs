use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard15() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardContent class="flex flex-col gap-5">
                <div class="flex items-center justify-between gap-3">
                    <h3 class="text-muted-foreground text-sm font-medium">"Revenue"</h3>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("-me-1.5").attr("aria-label", "More options")>
                            <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-48">
                            <DropdownMenuGroup>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                                    "Settings"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::TRIANGLE_ALERT_ICON decorative=false attr:aria-hidden="true" />
                                    "Add Alert"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::PIN_ICON decorative=false attr:aria-hidden="true" />
                                    "Pin to Dashboard"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                                    "Share"
                                </DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                    <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                                    "Remove"
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
                <div class="space-y-2.5">
                    <div class="flex items-center gap-2.5">
                        <span class="text-foreground text-2xl font-medium tracking-tight tabular-nums">
                            "$12.4k"
                        </span>
                        <Badge variant=BadgeVariant::SuccessLight>
                            <Icon icon=lucide::ARROW_UP_ICON decorative=false attr:aria-hidden="true" />
                            "12.5"
                            {"%"}
                        </Badge>
                    </div>
                    <Separator />
                    <div class="text-muted-foreground text-xs">
                        "Vs last month:"
                        {" "}
                        <span class="text-foreground font-medium tabular-nums">"$11.0k"</span>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}
