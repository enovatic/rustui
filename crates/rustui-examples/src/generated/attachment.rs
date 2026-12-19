// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/attachment (MIT, Keenthemes Inc). Ne pas modifier.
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

#[component]
pub fn CAttachment4() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-4">
            <div class="flex flex-col gap-2">
                <p class="text-muted-foreground text-xs font-medium">"Deliverable"</p>
                <Attachment class="w-full">
                    <AttachmentMedia>
                        <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                    </AttachmentMedia>
                    <AttachmentContent>
                        <AttachmentTitle>"billing-incident-report.pdf"</AttachmentTitle>
                        <AttachmentDescription>
                            "PDF"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            "2.3 MB"
                        </AttachmentDescription>
                    </AttachmentContent>
                </Attachment>
            </div>
            <div class="flex flex-col gap-2">
                <p class="text-muted-foreground text-xs font-medium">"Working files"</p>
                <Attachment size=AttachmentSize::Sm class="w-full">
                    <AttachmentMedia>
                        <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false attr:aria-hidden="true" />
                    </AttachmentMedia>
                    <AttachmentContent>
                        <AttachmentTitle>"refund-queue.csv"</AttachmentTitle>
                        <AttachmentDescription>
                            "CSV"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            "96 KB"
                        </AttachmentDescription>
                    </AttachmentContent>
                </Attachment>
                <Attachment size=AttachmentSize::Sm class="w-full">
                    <AttachmentMedia>
                        <Icon icon=lucide::FILE_JSON_ICON decorative=false attr:aria-hidden="true" />
                    </AttachmentMedia>
                    <AttachmentContent>
                        <AttachmentTitle>"webhook-replays.json"</AttachmentTitle>
                        <AttachmentDescription>
                            "JSON"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            "41 KB"
                        </AttachmentDescription>
                    </AttachmentContent>
                </Attachment>
            </div>
            <div class="flex flex-col gap-2">
                <p class="text-muted-foreground text-xs font-medium">"Cited snippets"</p>
                <AttachmentGroup attr:tabindex="0" attr:role="group" attr:aria-label="Cited snippets">
                    <Attachment size=AttachmentSize::Xs>
                        <AttachmentMedia>
                            <Icon icon=lucide::CODE_ICON decorative=false attr:aria-hidden="true" />
                        </AttachmentMedia>
                        <AttachmentContent>
                            <AttachmentTitle>"dunning.ts"</AttachmentTitle>
                        </AttachmentContent>
                    </Attachment>
                    <Attachment size=AttachmentSize::Xs>
                        <AttachmentMedia>
                            <Icon icon=lucide::CODE_ICON decorative=false attr:aria-hidden="true" />
                        </AttachmentMedia>
                        <AttachmentContent>
                            <AttachmentTitle>"webhook-router.ts"</AttachmentTitle>
                        </AttachmentContent>
                    </Attachment>
                    <Attachment size=AttachmentSize::Xs>
                        <AttachmentMedia>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                        </AttachmentMedia>
                        <AttachmentContent>
                            <AttachmentTitle>"retry-policy.md"</AttachmentTitle>
                        </AttachmentContent>
                    </Attachment>
                </AttachmentGroup>
            </div>
        </div>
    }
}
