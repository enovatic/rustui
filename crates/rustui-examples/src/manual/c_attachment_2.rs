use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

struct Source {
    id: &'static str,
    name: &'static str,
    icon: IconData,
}

static FILES: [Source; 6] = [
    Source { id: "churn", name: "churn-drivers.csv", icon: lucide::FILE_SPREADSHEET_ICON },
    Source { id: "pricing", name: "pricing-tiers-v4.xlsx", icon: lucide::FILE_SPREADSHEET_ICON },
    Source { id: "latency", name: "checkout-latency.png", icon: lucide::IMAGE_ICON },
    Source { id: "limits", name: "rate-limits.md", icon: lucide::FILE_TEXT_ICON },
    Source { id: "trace", name: "stack-trace-2041.log", icon: lucide::CODE_ICON },
    Source { id: "invoice", name: "invoice-3182.pdf", icon: lucide::FILE_TEXT_ICON },
];

#[component]
pub fn CAttachment2() -> impl IntoView {
    let attached_ids = RwSignal::new(vec!["churn", "pricing", "latency"]);
    let is_attached = move |file: &Source| attached_ids.with(|ids| ids.contains(&file.id));
    let attached = move || FILES.iter().filter(|file| is_attached(file)).collect::<Vec<_>>();
    let next = move || FILES.iter().find(|file| !is_attached(file));
    let summary = move || format!("{} of {} attached", attached_ids.with(Vec::len), FILES.len());
    let chip = move |file: &'static Source| {
        view! {
            <Attachment size=AttachmentSize::Xs class="max-w-52">
                <AttachmentMedia>
                    <Icon icon=file.icon />
                </AttachmentMedia>
                <AttachmentContent>
                    <AttachmentTitle>{file.name}</AttachmentTitle>
                </AttachmentContent>
                <AttachmentActions>
                    <AttachmentAction
                        r#type="button"
                        attr:aria-label=format!("Remove {}", file.name)
                        on:click=move |_| attached_ids.update(|ids| ids.retain(|id| *id != file.id))
                    >
                        <Icon icon=lucide::XICON />
                    </AttachmentAction>
                </AttachmentActions>
            </Attachment>
        }
    };
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col gap-2">
            <form on:submit=move |ev| ev.prevent_default()>
                <Field>
                    <FieldLabel html_for="reui-attachment-2" class="sr-only">
                        "Message the assistant"
                    </FieldLabel>
                    <InputGroup>
                        // Vide, le plateau garderait ses marges : il disparaît avec le dernier fichier.
                        <Show when=move || !attached_ids.with(Vec::is_empty)>
                            <InputGroupAddon align=InputGroupAddonAlign::BlockStart>
                                <AttachmentGroup attr:role="group" attr:aria-label="Attached files">
                                    <For each=attached key=|file| file.id children=chip />
                                </AttachmentGroup>
                            </InputGroupAddon>
                        </Show>
                        <InputGroupTextarea
                            attr:id="reui-attachment-2"
                            attr:placeholder="Ask about the billing incident..."
                            class="field-sizing-content max-h-32 min-h-10"
                        />
                        <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                            <InputGroupButton
                                r#type="button"
                                size=InputGroupButtonSize::IconSm
                                attr:aria-label="Attach a file"
                                attr:disabled=move || next().is_none()
                                on:click=move |_| {
                                    if let Some(file) = next() {
                                        attached_ids.update(|ids| ids.push(file.id));
                                    }
                                }
                            >
                                <Icon icon=lucide::PAPERCLIP_ICON />
                            </InputGroupButton>
                            <InputGroupText>{summary}</InputGroupText>
                            <InputGroupButton
                                r#type="submit"
                                size=InputGroupButtonSize::IconSm
                                variant=ButtonVariant::Default
                                class="ms-auto"
                            >
                                <Icon icon=lucide::ARROW_UP_ICON />
                                <span class="sr-only">"Send"</span>
                            </InputGroupButton>
                        </InputGroupAddon>
                    </InputGroup>
                </Field>
            </form>
            <span class="sr-only" aria-live="polite">
                {summary}
            </span>
        </div>
    }
}
