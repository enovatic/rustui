use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
