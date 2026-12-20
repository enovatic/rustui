use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTable15() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead class="w-12 text-center">"#"</TableHead>
                        <TableHead>"Player"</TableHead>
                        <TableHead>"Level"</TableHead>
                        <TableHead class="text-right">"Score"</TableHead>
                        <TableHead class="text-right">"Change"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"1"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Sarah Chen"</span>
                                    <span class="text-muted-foreground text-xs">"@sarahchen"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Diamond"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"12,840"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+320"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"2"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                    <AvatarFallback>"MJ"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Marcus Johnson"</span>
                                    <span class="text-muted-foreground text-xs">"@marcusj"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Platinum"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"11,250"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+180"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"3"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                    <AvatarFallback>"EP"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Emily Park"</span>
                                    <span class="text-muted-foreground text-xs">"@emilyp"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Platinum"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"10,890"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" class="text-destructive size-3.5" />
                                <span class="text-destructive">"-45"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"4"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"David Kim"</span>
                                    <span class="text-muted-foreground text-xs">"@davidk"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Gold"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"9,420"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+520"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="text-center text-sm font-bold">"5"</TableCell>
                        <TableCell>
                            <div class="flex items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sofia Davis" />
                                    <AvatarFallback>"SD"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-sm font-medium">"Sofia Davis"</span>
                                    <span class="text-muted-foreground text-xs">"@sofiad"</span>
                                </div>
                            </div>
                        </TableCell>
                        <TableCell>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Gold"</Badge>
                        </TableCell>
                        <TableCell class="text-right font-mono text-sm font-medium">"8,750"</TableCell>
                        <TableCell class="text-right">
                            <span class="inline-flex items-center gap-0.5 text-sm">
                                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" class="text-success size-3.5" />
                                <span class="text-success">"+90"</span>
                            </span>
                        </TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </div>
    }
}
