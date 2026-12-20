use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
