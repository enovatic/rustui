use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard6() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs gap-2 pt-5">
            <CardHeader class="flex items-center justify-between">
                <CardTitle>"Need a help in Claim?"</CardTitle>
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon)>
                        <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-48">
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>"Team Settings"</DropdownMenuLabel>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>
                                <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                                <span>"Manage members"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                                <span>"Team preferences"</span>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
                            <span>"Open dashboard"</span>
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </CardHeader>
            <CardContent class="mb-2">
                <p>"Go to this step by step guideline process on how to certify for your weekly benefits:"</p>
            </CardContent>
            <CardFooter>
                <Button size=ButtonSize::Sm>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <span class="text-xs">"@shadcn"</span>
                </Button>
            </CardFooter>
        </Card>
    }
}
