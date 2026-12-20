use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion2() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=true default_value=["security"]>
                <AccordionItem value="security">
                    <AccordionTrigger class="hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span>"Data Security"</span>
                        <Icon icon=lucide::PLUS_ICON class="text-muted-foreground ml-auto size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:hidden" />
                        <Icon icon=lucide::MINUS_ICON class="text-muted-foreground ml-auto hidden size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:inline" />
                    </AccordionTrigger>
                    <AccordionContent>
                        "We use industry-standard AES-256 encryption to protect your sensitive information at rest and in transit."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="integration">
                    <AccordionTrigger class="hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span>"API Integration"</span>
                        <Icon icon=lucide::PLUS_ICON class="text-muted-foreground ml-auto size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:hidden" />
                        <Icon icon=lucide::MINUS_ICON class="text-muted-foreground ml-auto hidden size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:inline" />
                    </AccordionTrigger>
                    <AccordionContent>
                        "Seamlessly connect with your favorite tools using our robust REST API and pre-built connectors."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="collaboration">
                    <AccordionTrigger class="hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span>"Team Collaboration"</span>
                        <Icon icon=lucide::PLUS_ICON class="text-muted-foreground ml-auto size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:hidden" />
                        <Icon icon=lucide::MINUS_ICON class="text-muted-foreground ml-auto hidden size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:inline" />
                    </AccordionTrigger>
                    <AccordionContent>
                        "Invite team members, assign roles, and work together in real-time on shared projects and documents."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
