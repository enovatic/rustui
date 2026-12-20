use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAccordion9() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true spacing=FrameSpacing::Sm>
                <FramePanel>
                    <Accordion multiple=false default_value=["1"] class="border-none">
                        <AccordionItem value="1" class="border-none bg-transparent p-0 **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 hover:no-underline">
                                <div class="flex items-center gap-2">
                                    <Avatar class="size-8 border">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-xs">"AJ"</AvatarFallback>
                                    </Avatar>
                                    <div class="inline-flex items-center gap-2">
                                        <span class="text-foreground/90 font-semibold tracking-tight">
                                            "Alex Johnson"
                                        </span>
                                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                            "Admin"
                                        </Badge>
                                    </div>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground py-0 pl-11">
                                "Alex has full administrative access to the platform, including billing management, user provisioning, and security configurations."
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["1"] class="border-none">
                        <AccordionItem value="2" class="border-none bg-transparent p-0 **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 hover:no-underline">
                                <div class="flex items-center gap-2">
                                    <Avatar class="size-8 border">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-xs">"SC"</AvatarFallback>
                                    </Avatar>
                                    <div class="inline-flex items-center gap-2">
                                        <span class="text-foreground/90 font-semibold tracking-tight">
                                            "Sarah Chen"
                                        </span>
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "Viewer"
                                        </Badge>
                                    </div>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground py-0 pl-11">
                                "Sarah has read-only access to projects and reports. She cannot modify settings or invite new members."
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["1"] class="border-none">
                        <AccordionItem value="3" class="border-none bg-transparent p-0 **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 hover:no-underline">
                                <div class="flex items-center gap-2">
                                    <Avatar class="size-8 border">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-xs">"MR"</AvatarFallback>
                                    </Avatar>
                                    <div class="inline-flex items-center gap-2">
                                        <span class="text-foreground/90 font-semibold tracking-tight">
                                            "Michael Rodriguez"
                                        </span>
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "Editor"
                                        </Badge>
                                    </div>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground py-0 pl-11">
                                "Michael is part of the design team and has permissions to edit projects, manage assets, and update design system components."
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
            </Frame>
        </div>
    }
}
