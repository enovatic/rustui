use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBubble1() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader class="flex flex-row items-center gap-3 border-b">
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Lena Ortiz" />
                    <AvatarFallback>"LO"</AvatarFallback>
                </Avatar>
                <div class="flex min-w-0 flex-col gap-1">
                    <CardTitle>"Lena Ortiz"</CardTitle>
                    <CardDescription>"Billing support, replies in a few minutes"</CardDescription>
                </div>
            </CardHeader>
            <CardContent class="flex flex-col gap-3">
                <Bubble align=BubbleAlign::End variant=BubbleVariant::Default>
                    <BubbleContent>
                        <span class="sr-only">"You said: "</span>
                        "Invoice INV-4417 was charged twice on Tuesday. Can you take a look?"
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::Start variant=BubbleVariant::Muted>
                    <BubbleContent>
                        <span class="sr-only">"Lena said: "</span>
                        "Checking now. I can see two authorisations against INV-4417, both for $248.00."
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::Start variant=BubbleVariant::Muted>
                    <BubbleContent>
                        <span class="sr-only">"Lena said: "</span>
                        "The second one was a retry after the processor timed out, so only the first should have settled."
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::End variant=BubbleVariant::Default>
                    <BubbleContent>
                        <span class="sr-only">"You said: "</span>
                        "That matches the bank statement. Please refund the retry."
                    </BubbleContent>
                </Bubble>
                <Bubble align=BubbleAlign::Start variant=BubbleVariant::Muted>
                    <BubbleContent>
                        <span class="sr-only">"Lena said: "</span>
                        "Refunded. It leaves us today and reaches your card in 3 to 5 business days."
                    </BubbleContent>
                </Bubble>
            </CardContent>
        </Card>
    }
}
