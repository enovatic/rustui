use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
