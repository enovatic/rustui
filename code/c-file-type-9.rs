use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CFileType9() -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let value = RwSignal::new("Q3 report.pdf".to_string());
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            <div class="flex flex-col gap-3">
                <Field>
                    <FieldLabel html_for="c-file-type-9-id-value">
                        "File name, path, URL or MIME type"
                    </FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) size=FileTypeSize::Mini attr:aria-hidden="true" />
                        </InputGroupAddon>
                        <InputGroupInput attr:id="c-file-type-9-id-value" prop:value=move || value.get() attr:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:placeholder="invoice.docx or image/png" attr:autocomplete="off" attr:spellcheck="false" {..} node_ref=input_ref />
                        {move || (!value.get().is_empty()).then(|| view! {
                                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                    <InputGroupButton size=InputGroupButtonSize::IconXs attr:aria-label="Clear" on:click=move |_| {
                                            value.set("".to_string());
                                            let _ = input_ref.get_untracked().map(|el| el.focus());
                                        }>
                                        <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                                    </InputGroupButton>
                                </InputGroupAddon>
                        })}
                    </InputGroup>
                </Field>
                <div role="group" aria-labelledby="c-file-type-9-id-samples" class="flex flex-wrap items-center gap-1.5">
                    <span id="c-file-type-9-id-samples" class="text-muted-foreground me-1 text-xs">
                        "Try"
                    </span>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("Q3 report.pdf".to_string())>
                        <span class="truncate">"Q3 report.pdf"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("photos/IMG_2041.HEIC".to_string())>
                        <span class="truncate">"photos/IMG_2041.HEIC"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("video/quicktime".to_string())>
                        <span class="truncate">"video/quicktime"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("assets/".to_string())>
                        <span class="truncate">"assets/"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set(".env.local".to_string())>
                        <span class="truncate">".env.local"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("https://example.com/data.csv?v=2".to_string())>
                        <span class="truncate">"https://example.com/data.csv?v=2"</span>
                    </Button>
                </div>
            </div>
            <Card>
                <CardContent>
                    <div class="grid grid-cols-4 justify-items-center gap-4">
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Outline size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Outline"</span>
                        </div>
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Solid size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Solid"</span>
                        </div>
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Light size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Light"</span>
                        </div>
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Mono size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Mono"</span>
                        </div>
                    </div>
                </CardContent>
                <CardFooter>
                    <div role="status" class="flex min-w-0 flex-1 flex-col gap-1">
                        <dl class="flex min-w-0 flex-wrap gap-x-6 gap-y-1">
                            <div class="flex min-w-0 gap-2">
                                <dt class="text-muted-foreground">"Type"</dt>
                                <dd class="truncate font-mono">{move || get_file_type(&value.get())}</dd>
                            </div>
                            <div class="flex gap-2">
                                <dt class="text-muted-foreground">"Family"</dt>
                                <dd class="font-mono">
                                    {move || get_file_type_category(&get_file_type(&value.get())).as_str()}
                                </dd>
                            </div>
                        </dl>
                        {move || (value.get().trim().to_string().is_empty() || (get_file_type(&value.get()) == "empty" || get_file_type_category(&get_file_type(&value.get())).as_str() == "file")).then(|| view! {
                                <p class="text-muted-foreground text-xs">
                                    {move || if value.get().trim().to_string().is_empty() { Some("Nothing to resolve yet, so it shows a blank page.") } else if get_file_type(&value.get()) == "empty" { Some("No extension or known MIME type, so it shows a blank page.") } else if get_file_type_category(&get_file_type(&value.get())).as_str() == "file" { Some("Unknown extension, so it shows a neutral page with its label.") } else { None }}
                                </p>
                        })}
                    </div>
                </CardFooter>
            </Card>
        </div>
    }
}
