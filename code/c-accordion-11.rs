use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion11() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["pos-app"] class="border-border rounded-lg overflow-hidden border">
                <AccordionItem value="add-products" class="bg-transparent px-4">
                    <AccordionTrigger class="items-center py-4 font-semibold hover:no-underline">
                        <div class="flex w-full items-center justify-between pr-4">
                            <div class="flex items-center justify-center gap-3">
                                <div class="flex size-5 items-center justify-center">
                                    <Icon icon=lucide::CIRCLE_CHECK_ICON class="fill-success text-background size-5" />
                                </div>
                                <span class="text-sm font-medium">"Add products"</span>
                            </div>
                            <Badge variant=BadgeVariant::SuccessLight>"Ready"</Badge>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pr-0 pb-4 pl-8 leading-relaxed">
                        "Your products have been successfully added and are ready for sale."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="pos-app" class="bg-transparent px-4">
                    <AccordionTrigger class="items-center py-4 font-semibold hover:no-underline">
                        <div class="flex w-full items-center justify-between pr-4">
                            <div class="flex items-center gap-3">
                                <div class="flex size-5 items-center justify-center rounded-full bg-yellow-100 dark:bg-yellow-950">
                                    <div class="size-2 rounded-full bg-yellow-500" />
                                </div>
                                <span class="text-foreground text-sm font-medium">
                                    "Get the point of sale application"
                                </span>
                            </div>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="pt-2 pl-8">
                        <div class="flex flex-col gap-6 md:flex-row md:items-start md:justify-between">
                            <div class="flex-1 space-y-6">
                                <p class="text-muted-foreground text-sm leading-relaxed">
                                    "Scan the QR code or send yourself the link to get the app. The mobile app is where you'll manage orders, track inventory, and view analytics on the go."
                                </p>
                                <ButtonGroup>
                                    <Input attr:placeholder="james@alignui.com" />
                                    <Button variant=ButtonVariant::Outline attr:aria-label="Send link">
                                        "Send link"
                                    </Button>
                                </ButtonGroup>
                            </div>
                            <div class="bg-muted/30 border-border rounded-lg flex shrink-0 items-center justify-center border p-3">
                                <Icon icon=lucide::QR_CODE_ICON class="size-20" stroke_width="1.5" />
                            </div>
                        </div>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="price-stock" class="bg-transparent px-4">
                    <AccordionTrigger class="items-center py-4 font-semibold hover:no-underline">
                        <div class="flex w-full items-center justify-between pr-4">
                            <div class="flex items-center gap-3">
                                <div class="flex size-5 items-center justify-center">
                                    <Spinner class="opacity-60" />
                                </div>
                                <span class="text-muted-foreground text-sm font-medium">
                                    "Product price & stock"
                                </span>
                            </div>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pl-8 text-sm leading-relaxed">
                        "Configure your product pricing and manage stock levels across all locations."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
