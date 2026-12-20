use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-fit flex-col gap-5">
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"outline"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Outline />
                    <FileType r#type="docx" variant=FileTypeVariant::Outline />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Outline />
                    <FileType r#type="jpg" variant=FileTypeVariant::Outline />
                    <FileType r#type="zip" variant=FileTypeVariant::Outline />
                </div>
            </div>
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"solid"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Solid />
                    <FileType r#type="docx" variant=FileTypeVariant::Solid />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Solid />
                    <FileType r#type="jpg" variant=FileTypeVariant::Solid />
                    <FileType r#type="zip" variant=FileTypeVariant::Solid />
                </div>
            </div>
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"light"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Light />
                    <FileType r#type="docx" variant=FileTypeVariant::Light />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Light />
                    <FileType r#type="jpg" variant=FileTypeVariant::Light />
                    <FileType r#type="zip" variant=FileTypeVariant::Light />
                </div>
            </div>
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"mono"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Mono />
                    <FileType r#type="docx" variant=FileTypeVariant::Mono />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Mono />
                    <FileType r#type="jpg" variant=FileTypeVariant::Mono />
                    <FileType r#type="zip" variant=FileTypeVariant::Mono />
                </div>
            </div>
        </div>
    }
}
