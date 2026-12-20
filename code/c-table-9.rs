use leptos::prelude::*;
use rustui::*;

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
