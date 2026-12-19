// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/message (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CMessage1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <Message>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Staging is green on 4.2. Want me to promote it?"</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>
                            "Hold it. The billing migration has to go out in the same release."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Understood. The migration lands after the 2pm review."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>"Then I will cut the tag straight after."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </div>
    }
}

#[component]
pub fn CMessage2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <Message>
                <MessageAvatar class="overflow-visible">
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                        <AvatarFallback>"MR"</AvatarFallback>
                        <AvatarBadge class="bg-green-500">
                            <span class="sr-only">"Online"</span>
                        </AvatarBadge>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>
                            "eu-west checkout is timing out. It started around 14:05."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>"Looking now. Is it every request or one route?"</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageAvatar class="overflow-visible">
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                        <AvatarFallback>"MR"</AvatarFallback>
                        <AvatarBadge class="bg-green-500">
                            <span class="sr-only">"Online"</span>
                        </AvatarBadge>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>
                            "Only POST /api/checkout/confirm. p95 went from 240ms to 3.1s and the error rate is sitting at 4.2 percent. Every other route in the region is flat."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>"Pulling the traces for that window now."</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </div>
    }
}

#[component]
pub fn CMessage3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-7">
            <Message>
                <MessageContent>
                    <MessageHeader class="gap-1.5">
                        "Emma Wilson"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        <span class="tabular-nums">"09:38"</span>
                    </MessageHeader>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>
                            "The invoice template is missing the VAT line on EU orders."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>
                            "Fixed on the 4.2 branch. It ships with tonight's release."
                        </BubbleContent>
                    </Bubble>
                    <MessageFooter>"Read 09:41"</MessageFooter>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    <MessageHeader class="gap-1.5">
                        "Emma Wilson"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        <span class="tabular-nums">"09:42"</span>
                    </MessageHeader>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Then I will re-run the January batch once it is out."</BubbleContent>
                    </Bubble>
                    <MessageFooter class="gap-1.5">
                        <span>"Edited"</span>
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        <span class="tabular-nums">"09:44"</span>
                    </MessageFooter>
                </MessageContent>
            </Message>
        </div>
    }
}

#[component]
pub fn CMessage5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Attachment orientation=AttachmentOrientation::Vertical class="w-full max-w-56">
                        <AttachmentMedia variant=AttachmentMediaVariant::Image>
                            <img src="https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?auto=format&fit=crop&w=448&h=448&q=80" alt="Gradient artwork for the release banner" width="448" height="448" loading="lazy" decoding="async" />
                        </AttachmentMedia>
                        <AttachmentContent>
                            <AttachmentTitle>"hero-gradient.png"</AttachmentTitle>
                            <AttachmentDescription>"PNG, 212 KB"</AttachmentDescription>
                        </AttachmentContent>
                    </Attachment>
                    <Bubble>
                        <BubbleContent>
                            "Here is the new release banner. Can you send the palette over?"
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                        <AvatarFallback>"MR"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble variant=BubbleVariant::Muted>
                        <BubbleContent>"Exported, one row per token."</BubbleContent>
                    </Bubble>
                    <Attachment>
                        <AttachmentMedia>
                            <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false attr:aria-hidden="true" />
                        </AttachmentMedia>
                        <AttachmentContent>
                            <AttachmentTitle>"palette-tokens.csv"</AttachmentTitle>
                            <AttachmentDescription>"CSV, 184 KB"</AttachmentDescription>
                        </AttachmentContent>
                        <AttachmentActions>
                            <AttachmentAction r#type="button" variant=ButtonVariant::Secondary size=ButtonSize::IconSm attr:aria-label="Download palette-tokens.csv" attr:title="Download">
                                <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                            </AttachmentAction>
                        </AttachmentActions>
                    </Attachment>
                </MessageContent>
            </Message>
        </div>
    }
}

#[component]
pub fn CMessage6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-6">
            <MessageGroup>
                <Message>
                    <MessageAvatar />
                    <MessageContent>
                        <MessageHeader>"Alex Johnson"</MessageHeader>
                        <Bubble variant=BubbleVariant::Muted>
                            <BubbleContent>"I pulled the eu-west traces for 14:00 to 14:10."</BubbleContent>
                        </Bubble>
                    </MessageContent>
                </Message>
                <Message>
                    <MessageAvatar />
                    <MessageContent>
                        <Bubble variant=BubbleVariant::Muted>
                            <BubbleContent>"Every slow request goes through the tax service."</BubbleContent>
                        </Bubble>
                    </MessageContent>
                </Message>
                <Message>
                    <MessageAvatar>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                    </MessageAvatar>
                    <MessageContent>
                        <Bubble variant=BubbleVariant::Muted>
                            <BubbleContent>
                                "It is a retry loop, not the database. Two retries at 400ms each."
                            </BubbleContent>
                        </Bubble>
                    </MessageContent>
                </Message>
            </MessageGroup>
            <Message align=MessageAlign::End>
                <MessageAvatar>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                        <AvatarFallback>"EW"</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <Bubble>
                        <BubbleContent>
                            "That lines up with the 14:04 deploy. Rolling the tax client back."
                        </BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </div>
    }
}
