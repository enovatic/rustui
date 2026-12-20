use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAccordion8() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["details"] class="space-y-2 border-none">
                <AccordionItem value="product-info" class="border-border rounded-lg border bg-transparent px-4">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Product Overview"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground h-auto">
                        "This product is designed for high-performance enterprise environments requiring maximum reliability."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="details" class="border-border rounded-lg border bg-transparent px-4">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Additional Details"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground h-auto">
                        <Accordion multiple=false default_value=["sub-item-1"] class="space-y-2 border-none">
                            <AccordionItem value="sub-item-1" class="border-border rounded-lg border bg-transparent px-3">
                                <AccordionTrigger class="text-foreground items-center py-3 font-medium hover:no-underline">
                                    "Technical Specifications"
                                </AccordionTrigger>
                                <AccordionContent class="text-sm">
                                    "Detailed technical specs including dimensions, weight, and power requirements."
                                </AccordionContent>
                            </AccordionItem>
                            <AccordionItem value="sub-item-2" class="border-border rounded-lg border bg-transparent px-3">
                                <AccordionTrigger class="text-foreground items-center py-3 font-medium hover:no-underline">
                                    "Compatibility"
                                </AccordionTrigger>
                                <AccordionContent class="text-sm">
                                    "List of supported devices and operating systems for this product."
                                </AccordionContent>
                            </AccordionItem>
                        </Accordion>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="shipping" class="border-border rounded-lg border bg-transparent px-4">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Shipping & Returns"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground h-auto">
                        "Free standard shipping on orders over $500. 30-day return policy applies."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
