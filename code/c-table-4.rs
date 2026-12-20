use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
