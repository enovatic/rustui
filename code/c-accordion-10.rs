use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion10() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["item-1"]>
                <AccordionItem value="item-1">
                    <AccordionTrigger class="flex-row-reverse items-center justify-end gap-3 py-3 hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span class="text-foreground/90 font-medium">"Can I use this for my project?"</span>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-90" />
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground ps-7 leading-relaxed">
                        "Yes, you can use ReUI for any of your personal or commercial projects. The library is distributed under the MIT license."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-2">
                    <AccordionTrigger class="flex-row-reverse items-center justify-end gap-3 py-3 hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span class="text-foreground/90 font-medium">"Is there a Figma file available?"</span>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-90" />
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground ps-7 leading-relaxed">
                        "We are currently working on a comprehensive Figma design system that will be released soon to all ReUI users."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-3">
                    <AccordionTrigger class="flex-row-reverse items-center justify-end gap-3 py-3 hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span class="text-foreground/90 font-medium">"How do I contribute to ReUI?"</span>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-90" />
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground ps-7 leading-relaxed">
                        "You can contribute by reporting bugs, suggesting features, or submitting pull requests on our GitHub repository."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
