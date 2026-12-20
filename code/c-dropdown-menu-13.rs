use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit gap-2")>
                    <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                    "Share"
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-48" align=Align::Start>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Share via"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
                            "Email"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::MESSAGE_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
                            "Message"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::LINK_ICON decorative=false attr:aria-hidden="true" />
                            "Copy Link"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Export as"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "PDF"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false attr:aria-hidden="true" />
                            "CSV"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                            "PNG"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::PRINTER_ICON decorative=false attr:aria-hidden="true" />
                        "Print"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
