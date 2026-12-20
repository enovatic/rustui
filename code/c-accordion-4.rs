use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion4() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Card>
                <CardHeader>
                    <CardTitle>"Subscription & Billing"</CardTitle>
                    <CardDescription>
                        "Common questions about your account, plans, and payments"
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Accordion multiple=true default_value=["plans"]>
                        <AccordionItem value="plans">
                            <AccordionTrigger>"What subscription plans do you offer?"</AccordionTrigger>
                            <AccordionContent>
                                <p>
                                    <a href="#" class="text-primary hover:underline">
                                        "Annual billing is available"
                                    </a>
                                    " "
                                    {"with a 20% discount. All plans include a 14-day free trial with no credit card required."}
                                </p>
                                <Button size=ButtonSize::Sm class="mt-4">
                                    "View plans"
                                    <Icon icon=lucide::ARROW_UP_RIGHT_ICON class="size-4" />
                                </Button>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="billing">
                            <AccordionTrigger>"How does billing work?"</AccordionTrigger>
                            <AccordionContent>
                                <p>
                                    "Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers."
                                </p>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="security">
                            <AccordionTrigger>"Is my data secure?"</AccordionTrigger>
                            <AccordionContent>
                                <p>
                                    "We take security seriously. All data is encrypted at rest using AES-256 and in transit via TLS 1.3. We perform regular third-party security audits and maintain SOC 2 Type II compliance."
                                </p>
                                <p>
                                    "You can also enable multi-factor authentication (MFA) and single sign-on (SSO) for additional security."
                                </p>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </CardContent>
            </Card>
        </div>
    }
}
