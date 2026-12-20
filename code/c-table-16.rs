use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTable16() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <div class="bg-background overflow-hidden rounded-lg border">
                <Table>
                    <TableBody>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 w-40 py-2 text-sm font-medium">
                                "Employee"
                            </TableCell>
                            <TableCell class="py-2">
                                <div class="flex items-center gap-2">
                                    <Avatar size=AvatarSize::Sm>
                                        <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback>"SC"</AvatarFallback>
                                    </Avatar>
                                    <div class="flex flex-col leading-none">
                                        <span class="text-sm font-medium">"Sarah Chen"</span>
                                        <span class="text-muted-foreground text-xs">
                                            "Lead Product Designer"
                                        </span>
                                    </div>
                                </div>
                            </TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Department"</TableCell>
                            <TableCell class="py-2 text-sm">"Design & User Experience"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Email"</TableCell>
                            <TableCell class="text-primary py-2 text-sm">"sarah.chen@acmecorp.com"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Location"</TableCell>
                            <TableCell class="py-2 text-sm">"San Francisco, CA"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Status"</TableCell>
                            <TableCell class="py-2">
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
                            </TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Start Date"</TableCell>
                            <TableCell class="py-2 text-sm">"March 15, 2022"</TableCell>
                        </TableRow>
                        <TableRow class="*:border-border hover:bg-transparent [&>:not(:last-child)]:border-r">
                            <TableCell class="bg-muted/50 py-2 text-sm font-medium">"Reports To"</TableCell>
                            <TableCell class="py-2 text-sm">"James Rodriguez, VP of Design"</TableCell>
                        </TableRow>
                    </TableBody>
                </Table>
            </div>
        </div>
    }
}
