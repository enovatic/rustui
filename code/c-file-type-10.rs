use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType10() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-4">
            <div class="flex items-center gap-3">
                <FileType r#type="empty" variant=FileTypeVariant::Light size=FileTypeSize::Xl label="CA-1042" />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <p class="truncate text-sm font-medium">"Supply agreement"</p>
                    <p class="text-muted-foreground truncate text-sm">
                        "Northwind Foods"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        "4"
                        {" revisions"}
                    </p>
                </div>
            </div>
            <ItemGroup attr:aria-label="Revisions">
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-signed.pdf") variant=FileTypeVariant::Light label="SIGNED" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-signed.pdf"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "Countersigned"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-10-04">"Oct 4"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-v3.docx") variant=FileTypeVariant::Light label="V3" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-v3.docx"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "Counsel review"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-09-28">"Sep 28"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-v2.docx") variant=FileTypeVariant::Light label="V2" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-v2.docx"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "Pricing schedule added"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-09-19">"Sep 19"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-v1.docx") variant=FileTypeVariant::Light label="V1" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-v1.docx"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "First draft"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-09-12">"Sep 12"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
            </ItemGroup>
        </div>
    }
}
