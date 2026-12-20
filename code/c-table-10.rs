use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
