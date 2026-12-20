use leptos::prelude::*;
use rustui::*;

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
