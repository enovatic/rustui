use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAccordion5() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["item-1"] class="border-border rounded-lg overflow-hidden border">
                <AccordionItem value="item-1" disabled=false class="data-open:bg-muted/50 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="px-4 py-4 hover:no-underline">
                        "Can I access my account history?"
                    </AccordionTrigger>
                    <AccordionContent class="px-4! pt-0 pb-4">
                        "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-2" disabled=true class="data-open:bg-muted/50 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="px-4 py-4 hover:no-underline">
                        "Premium feature information (Locked)"
                    </AccordionTrigger>
                    <AccordionContent class="px-4! pt-0 pb-4">
                        "This section contains information about premium features. Upgrade your plan to access this content."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-3" disabled=false class="data-open:bg-muted/50 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="px-4 py-4 hover:no-underline">
                        "How do I update my email address?"
                    </AccordionTrigger>
                    <AccordionContent class="px-4! pt-0 pb-4">
                        "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
