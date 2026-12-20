use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAttachment1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-3">
            <p class="text-sm">
                "Here is the cohort breakdown you asked for. Numbers run through 30 September."
            </p>
            <Attachment class="w-full">
                <AttachmentMedia>
                    <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                </AttachmentMedia>
                <AttachmentContent>
                    <AttachmentTitle>"retention-cohorts-q3.pdf"</AttachmentTitle>
                    <AttachmentDescription>
                        "PDF"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        "1.9 MB"
                    </AttachmentDescription>
                </AttachmentContent>
                <AttachmentActions>
                    <AttachmentAction r#type="button" size=ButtonSize::IconSm variant=ButtonVariant::Secondary attr:aria-label="Download retention-cohorts-q3.pdf">
                        <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                    </AttachmentAction>
                </AttachmentActions>
            </Attachment>
        </div>
    }
}
