use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
