// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/table (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTable1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Table>
                <TableCaption>"A list of your recent invoices."</TableCaption>
                <TableHeader>
                    <TableRow>
                        <TableHead class="w-[100px]">"Invoice"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead>"Method"</TableHead>
                        <TableHead class="text-right">"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell class="text-sm font-medium">"INV001"</TableCell>
                        <TableCell class="text-sm">"Paid"</TableCell>
                        <TableCell class="text-sm">"Credit Card"</TableCell>
                        <TableCell class="text-right text-sm">"$250.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-sm font-medium">"INV002"</TableCell>
                        <TableCell class="text-sm">"Pending"</TableCell>
                        <TableCell class="text-sm">"PayPal"</TableCell>
                        <TableCell class="text-right text-sm">"$150.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-sm font-medium">"INV003"</TableCell>
                        <TableCell class="text-sm">"Unpaid"</TableCell>
                        <TableCell class="text-sm">"Bank Transfer"</TableCell>
                        <TableCell class="text-right text-sm">"$350.00"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Invoice"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-right">"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell class="font-medium">"INV001"</TableCell>
                        <TableCell>"Paid"</TableCell>
                        <TableCell class="text-right">"$250.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-medium">"INV002"</TableCell>
                        <TableCell>"Pending"</TableCell>
                        <TableCell class="text-right">"$150.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-medium">"INV003"</TableCell>
                        <TableCell>"Unpaid"</TableCell>
                        <TableCell class="text-right">"$350.00"</TableCell>
                    </TableRow>
                </TableBody>
                <TableFooter>
                    <TableRow>
                        <TableCell attr:colspan="2">"Total"</TableCell>
                        <TableCell class="text-right font-bold">"$750.00"</TableCell>
                    </TableRow>
                </TableFooter>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Card class="p-0">
                <CardContent class="p-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Task"</TableHead>
                                <TableHead class="text-right">"Status"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="font-medium">"Design homepage"</TableCell>
                                <TableCell class="text-right">
                                    <span class="inline-flex items-center rounded-full px-2 py-1 text-xs font-medium bg-green-500/10 text-green-700">
                                        "Completed"
                                    </span>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Implement API"</TableCell>
                                <TableCell class="text-right">
                                    <span class="inline-flex items-center rounded-full px-2 py-1 text-xs font-medium bg-yellow-500/10 text-yellow-700">
                                        "In Progress"
                                    </span>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Write tests"</TableCell>
                                <TableCell class="text-right">
                                    <span class="inline-flex items-center rounded-full px-2 py-1 text-xs font-medium bg-gray-500/10 text-gray-700">
                                        "Pending"
                                    </span>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CTable4() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Card class="p-0">
                <CardContent class="p-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Product"</TableHead>
                                <TableHead>"Price"</TableHead>
                                <TableHead class="text-right">"Actions"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="font-medium">"Wireless Mouse"</TableCell>
                                <TableCell>"$29.99"</TableCell>
                                <TableCell class="text-right">
                                    <DropdownMenu>
                                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                            <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                            <span class="sr-only">"Open menu"</span>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent align=Align::End>
                                            <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                            <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                                            <DropdownMenuSeparator />
                                            <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                                "Delete"
                                            </DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Mechanical Keyboard"</TableCell>
                                <TableCell>"$129.99"</TableCell>
                                <TableCell class="text-right">
                                    <DropdownMenu>
                                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                            <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                            <span class="sr-only">"Open menu"</span>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent align=Align::End>
                                            <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                            <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                                            <DropdownMenuSeparator />
                                            <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                                "Delete"
                                            </DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"USB-C Hub"</TableCell>
                                <TableCell>"$49.99"</TableCell>
                                <TableCell class="text-right">
                                    <DropdownMenu>
                                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                            <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                            <span class="sr-only">"Open menu"</span>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent align=Align::End>
                                            <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                            <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                                            <DropdownMenuSeparator />
                                            <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                                "Delete"
                                            </DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CTable5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Card class="p-0">
                <CardContent class="p-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Item"</TableHead>
                                <TableHead>"Quantity"</TableHead>
                                <TableHead class="text-right">"Price"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="font-medium">"Item Alpha"</TableCell>
                                <TableCell>
                                    <Input r#type="number" attr:value="1" class="h-8 w-20" attr:min="0" />
                                </TableCell>
                                <TableCell class="text-right">"$10.00"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Item Beta"</TableCell>
                                <TableCell>
                                    <Input r#type="number" attr:value="2" class="h-8 w-20" attr:min="0" />
                                </TableCell>
                                <TableCell class="text-right">"$20.00"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Item Gamma"</TableCell>
                                <TableCell>
                                    <Input r#type="number" attr:value="1" class="h-8 w-20" attr:min="0" />
                                </TableCell>
                                <TableCell class="text-right">"$30.00"</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CTable6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Frame spacing=FrameSpacing::Xs>
                <FramePanel class="p-0!">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Member"</TableHead>
                                <TableHead>"Role"</TableHead>
                                <TableHead>"Status"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                            <AvatarFallback>"SC"</AvatarFallback>
                                        </Avatar>
                                        <div class="flex flex-col">
                                            <span class="text-sm font-medium">"Sarah Chen"</span>
                                            <span class="text-muted-foreground text-xs">
                                                "sarah@example.com"
                                            </span>
                                        </div>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Admin"</Badge>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                        "Active"
                                    </Badge>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                            <AvatarFallback>"MJ"</AvatarFallback>
                                        </Avatar>
                                        <div class="flex flex-col">
                                            <span class="text-sm font-medium">"Marcus Johnson"</span>
                                            <span class="text-muted-foreground text-xs">
                                                "marcus@example.com"
                                            </span>
                                        </div>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>
                                        "Developer"
                                    </Badge>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                        "Active"
                                    </Badge>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                            <AvatarFallback>"EP"</AvatarFallback>
                                        </Avatar>
                                        <div class="flex flex-col">
                                            <span class="text-sm font-medium">"Emily Park"</span>
                                            <span class="text-muted-foreground text-xs">
                                                "emily@example.com"
                                            </span>
                                        </div>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                        "Designer"
                                    </Badge>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                        "Away"
                                    </Badge>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                            <AvatarFallback>"DK"</AvatarFallback>
                                        </Avatar>
                                        <div class="flex flex-col">
                                            <span class="text-sm font-medium">"David Kim"</span>
                                            <span class="text-muted-foreground text-xs">
                                                "david@example.com"
                                            </span>
                                        </div>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Viewer"</Badge>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Offline"</Badge>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CTable7() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Order"</TableHead>
                        <TableHead>"Customer"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-right">"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell class="font-mono text-sm">"#3210"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Olivia Martin" />
                                    <AvatarFallback>"OM"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Olivia Martin"</span>
                                    <span class="text-muted-foreground text-xs">"Feb 1, 2025"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Paid"</Badge>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$1,999.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-mono text-sm">"#3209"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Jackson Lee" />
                                    <AvatarFallback>"JL"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Jackson Lee"</span>
                                    <span class="text-muted-foreground text-xs">"Jan 28, 2025"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Pending"</Badge>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$39.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-mono text-sm">"#3208"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Isabella Nguyen" />
                                    <AvatarFallback>"IN"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Isabella Nguyen"</span>
                                    <span class="text-muted-foreground text-xs">"Jan 25, 2025"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Paid"</Badge>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$299.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-mono text-sm">"#3207"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="William Kim" />
                                    <AvatarFallback>"WK"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"William Kim"</span>
                                    <span class="text-muted-foreground text-xs">"Jan 22, 2025"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>
                                "Refunded"
                            </Badge>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$99.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-mono text-sm">"#3206"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sofia Davis" />
                                    <AvatarFallback>"SD"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Sofia Davis"</span>
                                    <span class="text-muted-foreground text-xs">"Jan 18, 2025"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Paid"</Badge>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$2,500.00"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable8() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Project"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead>"Team"</TableHead>
                        <TableHead class="text-right">"Due"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted rounded-sm flex size-8 shrink-0 items-center justify-center">
                                    <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Website Redesign"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Landing page and marketing site"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"In Progress"</Badge>
                        </TableCell>
                        <TableCell>
                            <AvatarGroup>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="SC" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="MJ" />
                                    <AvatarFallback>"MJ"</AvatarFallback>
                                </Avatar>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="EP" />
                                    <AvatarFallback>"EP"</AvatarFallback>
                                </Avatar>
                                <AvatarGroupCount>
                                    <span class="text-muted-foreground text-[0.625rem]">
                                        "+"
                                        {"2"}
                                    </span>
                                </AvatarGroupCount>
                            </AvatarGroup>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"Mar 15"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted rounded-sm flex size-8 shrink-0 items-center justify-center">
                                    <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Mobile App v2"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "iOS and Android release"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Review"</Badge>
                        </TableCell>
                        <TableCell>
                            <AvatarGroup>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="DK" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="SD" />
                                    <AvatarFallback>"SD"</AvatarFallback>
                                </Avatar>
                            </AvatarGroup>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"Apr 1"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted rounded-sm flex size-8 shrink-0 items-center justify-center">
                                    <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"API Integration"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Third-party payment gateway"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Completed"</Badge>
                        </TableCell>
                        <TableCell>
                            <AvatarGroup>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="MJ" />
                                    <AvatarFallback>"MJ"</AvatarFallback>
                                </Avatar>
                            </AvatarGroup>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"Feb 28"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted rounded-sm flex size-8 shrink-0 items-center justify-center">
                                    <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Analytics Dashboard"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Real-time metrics and reporting"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Planning"</Badge>
                        </TableCell>
                        <TableCell>
                            <AvatarGroup>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="SC" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="DK" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="EP" />
                                    <AvatarFallback>"EP"</AvatarFallback>
                                </Avatar>
                                <AvatarGroupCount>
                                    <span class="text-muted-foreground text-[0.625rem]">
                                        "+"
                                        {"4"}
                                    </span>
                                </AvatarGroupCount>
                            </AvatarGroup>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"May 10"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable9() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Frame spacing=FrameSpacing::Xs>
                <FramePanel class="p-0!">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"User"</TableHead>
                                <TableHead>"Action"</TableHead>
                                <TableHead>"Target"</TableHead>
                                <TableHead class="text-right">"Time"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                            <AvatarFallback>"SC"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm font-medium">"Sarah Chen"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Deployed"</Badge>
                                </TableCell>
                                <TableCell class="font-mono text-sm">"production"</TableCell>
                                <TableCell class="text-muted-foreground text-right text-sm">
                                    "2 minutes ago"
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                            <AvatarFallback>"MJ"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm font-medium">"Marcus Johnson"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Merged"</Badge>
                                </TableCell>
                                <TableCell class="font-mono text-sm">"feat/auth-flow"</TableCell>
                                <TableCell class="text-muted-foreground text-right text-sm">
                                    "15 minutes ago"
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                            <AvatarFallback>"EP"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm font-medium">"Emily Park"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>
                                        "Commented"
                                    </Badge>
                                </TableCell>
                                <TableCell class="font-mono text-sm">"PR #284"</TableCell>
                                <TableCell class="text-muted-foreground text-right text-sm">
                                    "1 hour ago"
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                            <AvatarFallback>"DK"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm font-medium">"David Kim"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm>
                                        "Reverted"
                                    </Badge>
                                </TableCell>
                                <TableCell class="font-mono text-sm">"hotfix/api-crash"</TableCell>
                                <TableCell class="text-muted-foreground text-right text-sm">
                                    "3 hours ago"
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell>
                                    <div class="flex items-center gap-3">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sofia Davis" />
                                            <AvatarFallback>"SD"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm font-medium">"Sofia Davis"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                        "Created"
                                    </Badge>
                                </TableCell>
                                <TableCell class="font-mono text-sm">"issue #512"</TableCell>
                                <TableCell class="text-muted-foreground text-right text-sm">
                                    "5 hours ago"
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CTable10() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Service"</TableHead>
                        <TableHead>"Plan"</TableHead>
                        <TableHead>"Billing"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-right">"Actions"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell>
                            <div class="flex flex-col">
                                <span class="text-sm font-medium">"Vercel Pro"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Next: "
                                    {"Mar 1, 2025"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Pro"</Badge>
                        </TableCell>
                        <TableCell class="text-sm">"$20/mo"</TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                        </TableCell>
                        <TableCell class="text-right">
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm class="h-7">
                                <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                "Manage"
                            </Button>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex flex-col">
                                <span class="text-sm font-medium">"GitHub Enterprise"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Next: "
                                    {"Mar 15, 2025"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Enterprise"</Badge>
                        </TableCell>
                        <TableCell class="text-sm">"$21/user/mo"</TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                        </TableCell>
                        <TableCell class="text-right">
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm class="h-7">
                                <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                "Manage"
                            </Button>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex flex-col">
                                <span class="text-sm font-medium">"Figma Organization"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Next: "
                                    {"Apr 1, 2025"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                "Organization"
                            </Badge>
                        </TableCell>
                        <TableCell class="text-sm">"$45/editor/mo"</TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                        </TableCell>
                        <TableCell class="text-right">
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm class="h-7">
                                <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                "Manage"
                            </Button>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex flex-col">
                                <span class="text-sm font-medium">"Slack Business+"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Next: "
                                    {"—"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>"Business+"</Badge>
                        </TableCell>
                        <TableCell class="text-sm">"$12.50/user/mo"</TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>
                                "Cancelled"
                            </Badge>
                        </TableCell>
                        <TableCell class="text-right">
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm class="h-7">
                                <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                "Manage"
                            </Button>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex flex-col">
                                <span class="text-sm font-medium">"Linear Standard"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Next: "
                                    {"Mar 20, 2025"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Standard"</Badge>
                        </TableCell>
                        <TableCell class="text-sm">"$8/user/mo"</TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Trial"</Badge>
                        </TableCell>
                        <TableCell class="text-right">
                            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm class="h-7">
                                <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                "Manage"
                            </Button>
                        </TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable11() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Product"</TableHead>
                        <TableHead>"Category"</TableHead>
                        <TableHead>"Stock"</TableHead>
                        <TableHead class="text-right">"Price"</TableHead>
                        <TableHead class="w-10" />
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted flex size-9 shrink-0 items-center justify-center rounded-sm">
                                    <Icon icon=lucide::PACKAGE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Ergonomic Desk Chair"</span>
                                    <span class="text-muted-foreground truncate font-mono text-xs">
                                        "FRN-001"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"Furniture"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                    "In Stock"
                                </Badge>
                                <span class="text-muted-foreground text-xs">
                                    "("
                                    {"124"}
                                    {")"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$549.00"</TableCell>
                        <TableCell>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Open menu"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                    <DropdownMenuItem>"Restock"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Archive"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted flex size-9 shrink-0 items-center justify-center rounded-sm">
                                    <Icon icon=lucide::PACKAGE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">
                                        "Wireless Noise-Canceling Headphones"
                                    </span>
                                    <span class="text-muted-foreground truncate font-mono text-xs">
                                        "AUD-042"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"Audio"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                    "Low Stock"
                                </Badge>
                                <span class="text-muted-foreground text-xs">
                                    "("
                                    {"8"}
                                    {")"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$349.99"</TableCell>
                        <TableCell>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Open menu"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                    <DropdownMenuItem>"Restock"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Archive"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted flex size-9 shrink-0 items-center justify-center rounded-sm">
                                    <Icon icon=lucide::PACKAGE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">r#"4K Ultra HD Monitor 32""#</span>
                                    <span class="text-muted-foreground truncate font-mono text-xs">
                                        "DSP-019"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"Displays"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>
                                    "Out of Stock"
                                </Badge>
                                <span class="text-muted-foreground text-xs">
                                    "("
                                    {"0"}
                                    {")"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$799.00"</TableCell>
                        <TableCell>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Open menu"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                    <DropdownMenuItem>"Restock"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Archive"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted flex size-9 shrink-0 items-center justify-center rounded-sm">
                                    <Icon icon=lucide::PACKAGE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Mechanical Keyboard RGB"</span>
                                    <span class="text-muted-foreground truncate font-mono text-xs">
                                        "INP-087"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"Input"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                    "In Stock"
                                </Badge>
                                <span class="text-muted-foreground text-xs">
                                    "("
                                    {"56"}
                                    {")"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$179.99"</TableCell>
                        <TableCell>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Open menu"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                    <DropdownMenuItem>"Restock"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Archive"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <div class="bg-muted flex size-9 shrink-0 items-center justify-center rounded-sm">
                                    <Icon icon=lucide::PACKAGE_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"USB-C Docking Station"</span>
                                    <span class="text-muted-foreground truncate font-mono text-xs">
                                        "ACC-033"
                                    </span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"Accessories"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                    "Low Stock"
                                </Badge>
                                <span class="text-muted-foreground text-xs">
                                    "("
                                    {"3"}
                                    {")"}
                                </span>
                            </div>
                        </TableCell>
                        <TableCell class="text-right text-sm font-medium">"$249.00"</TableCell>
                        <TableCell>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Open menu"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Edit"</DropdownMenuItem>
                                    <DropdownMenuItem>"Restock"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Archive"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable12() -> impl IntoView {
    view! {
        <Card class="mx-auto flex w-full max-w-2xl p-0">
            <CardContent class="p-0">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>"Name"</TableHead>
                            <TableHead>"Key"</TableHead>
                            <TableHead>"Permissions"</TableHead>
                            <TableHead>"Status"</TableHead>
                            <TableHead class="text-right">"Actions"</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <TableRow>
                            <TableCell>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Production API"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Last used: "
                                        {"2 minutes ago"}
                                    </span>
                                </div>
                            </TableCell>
                            <TableCell>
                                <code class="bg-muted rounded px-1.5 py-0.5 font-mono text-xs">
                                    "sk_live_••••••••4f3a"
                                </code>
                            </TableCell>
                            <TableCell>
                                <div class="flex gap-1">
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>"read"</Badge>
                                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"write"</Badge>
                                </div>
                            </TableCell>
                            <TableCell>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                            </TableCell>
                            <TableCell class="text-right">
                                <div class="flex justify-end gap-1">
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::COPY_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Copy key"</span>
                                    </Button>
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::ROTATE_CCW_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Regenerate key"</span>
                                    </Button>
                                </div>
                            </TableCell>
                        </TableRow>
                        <TableRow>
                            <TableCell>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Staging API"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Last used: "
                                        {"1 hour ago"}
                                    </span>
                                </div>
                            </TableCell>
                            <TableCell>
                                <code class="bg-muted rounded px-1.5 py-0.5 font-mono text-xs">
                                    "sk_test_••••••••8b2c"
                                </code>
                            </TableCell>
                            <TableCell>
                                <div class="flex gap-1">
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>"read"</Badge>
                                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"write"</Badge>
                                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Xs>
                                        "admin"
                                    </Badge>
                                </div>
                            </TableCell>
                            <TableCell>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                            </TableCell>
                            <TableCell class="text-right">
                                <div class="flex justify-end gap-1">
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::COPY_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Copy key"</span>
                                    </Button>
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::ROTATE_CCW_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Regenerate key"</span>
                                    </Button>
                                </div>
                            </TableCell>
                        </TableRow>
                        <TableRow>
                            <TableCell>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"CI/CD Pipeline"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Last used: "
                                        {"3 days ago"}
                                    </span>
                                </div>
                            </TableCell>
                            <TableCell>
                                <code class="bg-muted rounded px-1.5 py-0.5 font-mono text-xs">
                                    "sk_ci_••••••••1d9e"
                                </code>
                            </TableCell>
                            <TableCell>
                                <div class="flex gap-1">
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>"read"</Badge>
                                </div>
                            </TableCell>
                            <TableCell>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                            </TableCell>
                            <TableCell class="text-right">
                                <div class="flex justify-end gap-1">
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::COPY_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Copy key"</span>
                                    </Button>
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::ROTATE_CCW_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Regenerate key"</span>
                                    </Button>
                                </div>
                            </TableCell>
                        </TableRow>
                        <TableRow>
                            <TableCell>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Legacy Integration"</span>
                                    <span class="text-muted-foreground text-xs">
                                        "Last used: "
                                        {"30 days ago"}
                                    </span>
                                </div>
                            </TableCell>
                            <TableCell>
                                <code class="bg-muted rounded px-1.5 py-0.5 font-mono text-xs">
                                    "sk_old_••••••••7a5f"
                                </code>
                            </TableCell>
                            <TableCell>
                                <div class="flex gap-1">
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>"read"</Badge>
                                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"write"</Badge>
                                </div>
                            </TableCell>
                            <TableCell>
                                <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Sm>
                                    "Expired"
                                </Badge>
                            </TableCell>
                            <TableCell class="text-right">
                                <div class="flex justify-end gap-1">
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::COPY_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Copy key"</span>
                                    </Button>
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-7">
                                        <Icon icon=lucide::ROTATE_CCW_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        <span class="sr-only">"Regenerate key"</span>
                                    </Button>
                                </div>
                            </TableCell>
                        </TableRow>
                    </TableBody>
                </Table>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CTable13() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Name"</TableHead>
                        <TableHead>"Owner"</TableHead>
                        <TableHead>"Sharing"</TableHead>
                        <TableHead>"Size"</TableHead>
                        <TableHead class="text-right">"Modified"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="text-muted-foreground size-4 shrink-0" attr:aria-hidden="true" />
                                <span class="text-sm font-medium">"Q4 Financial Report.pdf"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <span class="text-sm">"Sarah Chen"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Team"</Badge>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"2.4 MB"</TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"2 hours ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-4 shrink-0" attr:aria-hidden="true" />
                                <span class="text-sm font-medium">"Brand Guidelines"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                    <AvatarFallback>"EP"</AvatarFallback>
                                </Avatar>
                                <span class="text-sm">"Emily Park"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Public"</Badge>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"—"</TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"1 day ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false class="text-muted-foreground size-4 shrink-0" attr:aria-hidden="true" />
                                <span class="text-sm font-medium">"Product Roadmap 2025.xlsx"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                    <AvatarFallback>"MJ"</AvatarFallback>
                                </Avatar>
                                <span class="text-sm">"Marcus Johnson"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Private"</Badge>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"856 KB"</TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"3 days ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Icon icon=lucide::IMAGE_ICON decorative=false class="text-muted-foreground size-4 shrink-0" attr:aria-hidden="true" />
                                <span class="text-sm font-medium">"App Screenshots"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <span class="text-sm">"David Kim"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Team"</Badge>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"48.2 MB"</TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"1 week ago"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Icon icon=lucide::PEN_TOOL_ICON decorative=false class="text-muted-foreground size-4 shrink-0" attr:aria-hidden="true" />
                                <span class="text-sm font-medium">"Architecture Diagram.fig"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <div class="flex items-center gap-2">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sofia Davis" />
                                    <AvatarFallback>"SD"</AvatarFallback>
                                </Avatar>
                                <span class="text-sm">"Sofia Davis"</span>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Restricted"</Badge>
                        </TableCell>
                        <TableCell class="text-muted-foreground text-sm">"12.8 MB"</TableCell>
                        <TableCell class="text-muted-foreground text-right text-sm">"2 weeks ago"</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable14() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Card class="p-0">
                <CardContent class="overflow-x-auto p-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead class="w-20">"ID"</TableHead>
                                <TableHead>"Issue"</TableHead>
                                <TableHead>"Assignee"</TableHead>
                                <TableHead>"Status"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="text-muted-foreground font-mono text-xs">
                                    "ISS-421"
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <span class="truncate text-sm font-medium">
                                            "Login page returns 500 on mobile"
                                        </span>
                                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>"Bug"</Badge>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                            <AvatarFallback>"SC"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm">"Sarah Chen"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Open"</Badge>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="text-muted-foreground font-mono text-xs">
                                    "ISS-420"
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <span class="truncate text-sm font-medium">
                                            "Add dark mode support"
                                        </span>
                                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>
                                            "Feature"
                                        </Badge>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                            <AvatarFallback>"MJ"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm">"Marcus Johnson"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                        "In Progress"
                                    </Badge>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="text-muted-foreground font-mono text-xs">
                                    "ISS-419"
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <span class="truncate text-sm font-medium">
                                            "Update user onboarding flow"
                                        </span>
                                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>
                                            "Improvement"
                                        </Badge>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                            <AvatarFallback>"EP"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm">"Emily Park"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>
                                        "In Review"
                                    </Badge>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="text-muted-foreground font-mono text-xs">
                                    "ISS-418"
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <span class="truncate text-sm font-medium">
                                            "Refactor API rate limiter module"
                                        </span>
                                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Xs>
                                            "Tech Debt"
                                        </Badge>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <div class="flex items-center gap-2">
                                        <Avatar size=AvatarSize::Sm>
                                            <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                            <AvatarFallback>"DK"</AvatarFallback>
                                        </Avatar>
                                        <span class="text-sm">"David Kim"</span>
                                    </div>
                                </TableCell>
                                <TableCell>
                                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                        "Closed"
                                    </Badge>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CTable15() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead class="w-12 text-center">"#"</TableHead>
                        <TableHead>"Player"</TableHead>
                        <TableHead>"Level"</TableHead>
                        <TableHead class="text-right">"Score"</TableHead>
                        <TableHead class="text-right">"Change"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"1"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Sarah Chen"</span>
                                    <span class="text-muted-foreground text-xs">"@sarahchen"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Diamond"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"12,840"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+320"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"2"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                    <AvatarFallback>"MJ"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Marcus Johnson"</span>
                                    <span class="text-muted-foreground text-xs">"@marcusj"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Platinum"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"11,250"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+180"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"3"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                    <AvatarFallback>"EP"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Emily Park"</span>
                                    <span class="text-muted-foreground text-xs">"@emilyp"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Platinum"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"10,890"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" class="text-destructive size-3.5" />
                                <span class="text-destructive">"-45"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"4"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"David Kim"</span>
                                    <span class="text-muted-foreground text-xs">"@davidk"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Gold"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"9,420"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+520"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"5"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sofia Davis" />
                                    <AvatarFallback>"SD"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Sofia Davis"</span>
                                    <span class="text-muted-foreground text-xs">"@sofiad"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Gold"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"8,750"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+90"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}

#[component]
pub fn CTable16() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <div class="bg-background overflow-hidden rounded-lg border">
                <Table>
                    <TableBody>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 w-40 py-2 text-sm font-medium">
                                "Employee"
                            </TableCell>
                            <TableCell class="py-2">
                                <div class="flex items-center gap-2">
                                    <Avatar size=AvatarSize::Sm>
                                        <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback>"SC"</AvatarFallback>
                                    </Avatar>
                                    <div class="flex flex-col leading-none">
                                        <span class="text-sm font-medium">"Sarah Chen"</span>
                                        <span class="text-muted-foreground text-xs">
                                            "Lead Product Designer"
                                        </span>
                                    </div>
                                </div>
                            </TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Department"</TableCell>
                            <TableCell class="py-2 text-sm">"Design & User Experience"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Email"</TableCell>
                            <TableCell class="text-primary py-2 text-sm">"sarah.chen@acmecorp.com"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Location"</TableCell>
                            <TableCell class="py-2 text-sm">"San Francisco, CA"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Status"</TableCell>
                            <TableCell class="py-2">
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                            </TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Start Date"</TableCell>
                            <TableCell class="py-2 text-sm">"March 15, 2022"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Reports To"</TableCell>
                            <TableCell class="py-2 text-sm">"James Rodriguez, VP of Design"</TableCell>
                        </TableRow>
                    </TableBody>
                </Table>
            </div>
        </div>
    }
}

#[component]
pub fn CTable17() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Frame spacing=FrameSpacing::Sm>
                <FrameHeader class="px-2!">
                    <FrameTitle>"Droplet Status"</FrameTitle>
                    <FrameDescription>
                        "Primary production server"
                        {" "}
                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"prod-api-us-east-1"</Badge>
                    </FrameDescription>
                </FrameHeader>
                <FramePanel class="p-0!">
                    <Table>
                        <TableBody>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 w-40 py-2 text-sm font-medium">
                                    "Status"
                                </TableCell>
                                <TableCell class="py-2">
                                    <div class="flex items-center gap-2">
                                        <span class="relative flex size-2">
                                            <span class="absolute inline-flex size-full animate-ping rounded-full bg-green-400 opacity-75" />
                                            <span class="relative inline-flex size-2 rounded-full bg-green-500" />
                                        </span>
                                        <span class="text-sm font-medium text-green-600 dark:text-green-400">
                                            "Operational"
                                        </span>
                                    </div>
                                </TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">
                                    "Instance Type"
                                </TableCell>
                                <TableCell class="py-2">
                                    <span class="font-mono text-sm">"c6g.2xlarge"</span>
                                </TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Region"</TableCell>
                                <TableCell class="py-2 text-sm">"US East (N. Virginia)"</TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">
                                    "CPU Usage"
                                </TableCell>
                                <TableCell class="py-2">
                                    <div class="flex items-center gap-3">
                                        <div class="bg-muted h-2 w-24 overflow-hidden rounded-full">
                                            <div class="bg-primary h-full rounded-full" style="width:42%" />
                                        </div>
                                        <span class="text-muted-foreground text-sm">"42%"</span>
                                    </div>
                                </TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Memory"</TableCell>
                                <TableCell class="py-2">
                                    <div class="flex items-center gap-3">
                                        <div class="bg-muted h-2 w-24 overflow-hidden rounded-full">
                                            <div class="h-full rounded-full bg-amber-500" style="width:67%" />
                                        </div>
                                        <span class="text-muted-foreground text-sm">"10.7 / 16 GB"</span>
                                    </div>
                                </TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Uptime"</TableCell>
                                <TableCell class="py-2 text-sm">"47 days, 12 hours"</TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">"OS"</TableCell>
                                <TableCell class="py-2 text-sm">"Amazon Linux 2023"</TableCell>
                            </TableRow>
                            <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                                <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Tags"</TableCell>
                                <TableCell class="py-2">
                                    <div class="flex flex-wrap gap-1.5">
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "production"
                                        </Badge>
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "api"
                                        </Badge>
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "critical"
                                        </Badge>
                                    </div>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </FramePanel>
            </Frame>
        </div>
    }
}
