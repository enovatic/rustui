use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion6() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["account"] class="space-y-3 border-0">
                <AccordionItem value="account" class="border-border bg-card rounded-lg border px-2 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="items-center px-1 py-3 font-semibold hover:no-underline">
                        <div class="flex items-center gap-3">
                            <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                            </div>
                            <span>"Account Settings"</span>
                            <Badge variant=BadgeVariant::SuccessLight>"New"</Badge>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground px-2 pt-0 pb-4 leading-relaxed">
                        <div class="pl-11">
                            "Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here."
                        </div>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="privacy" class="border-border bg-card rounded-lg border px-2 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="items-center px-1 py-3 font-semibold hover:no-underline">
                        <div class="flex items-center gap-3">
                            <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                            </div>
                            <span>"Privacy & Security"</span>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground px-2 pt-0 pb-4 leading-relaxed">
                        <div class="pl-11">
                            "Control who can see your profile and what data we collect. View our latest security audits and transparency reports."
                        </div>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="support" class="border-border bg-card rounded-lg border px-2 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="items-center px-1 py-3 font-semibold hover:no-underline">
                        <div class="flex items-center gap-3">
                            <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                <Icon icon=lucide::HELP_CIRCLE_ICON class="text-muted-foreground size-4" />
                            </div>
                            <span>"Help & Support"</span>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground px-2 pt-0 pb-4 leading-relaxed">
                        <div class="pl-11">
                            "Access our help center, community forums, and contact support. We're here to help you 24/7."
                        </div>
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
