use leptos::prelude::*;
use rustui::*;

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
