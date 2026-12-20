use leptos::prelude::*;
use rustui::*;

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
