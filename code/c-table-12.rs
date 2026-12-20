use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
