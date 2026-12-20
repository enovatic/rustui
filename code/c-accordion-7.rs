use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion7() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true spacing=FrameSpacing::Sm>
                <FramePanel>
                    <Accordion multiple=false default_value=["account"] class="border-none">
                        <AccordionItem value="account" class="border-none bg-transparent **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 font-semibold hover:no-underline">
                                <div class="flex items-center gap-3">
                                    <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                        <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <span>"Account Settings"</span>
                                    <Badge variant=BadgeVariant::SuccessLight class="ms-1">"New"</Badge>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground p-0 ps-1!">
                                <div class="ps-11! pe-2">
                                    "Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here."
                                </div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["account"] class="border-none">
                        <AccordionItem value="privacy" class="border-none bg-transparent **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 font-semibold hover:no-underline">
                                <div class="flex items-center gap-3">
                                    <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                        <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <span>"Privacy & Security"</span>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground p-0 ps-1!">
                                <div class="ps-11! pe-2">
                                    "Control who can see your profile and what data we collect. View our latest security audits and transparency reports."
                                </div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["account"] class="border-none">
                        <AccordionItem value="support" class="border-none bg-transparent **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 font-semibold hover:no-underline">
                                <div class="flex items-center gap-3">
                                    <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                        <Icon icon=lucide::HELP_CIRCLE_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <span>"Help & Support"</span>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground p-0 ps-1!">
                                <div class="ps-11! pe-2">
                                    "Access our help center, community forums, and contact support. We're here to help you 24/7."
                                </div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
            </Frame>
        </div>
    }
}
