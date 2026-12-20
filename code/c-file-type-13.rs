use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CFileType13() -> impl IntoView {
    view! {
        <ul class="mx-auto grid w-fit grid-cols-3 gap-x-8 gap-y-6">
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="pdf" icon=|| view! {
                            <Icon icon=lucide::LOCK_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="pdf" icon=|| view! {
                            <Icon icon=lucide::LOCK_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Locked PDF"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="docx" icon=|| view! {
                            <Icon icon=lucide::SHIELD_CHECK_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="docx" icon=|| view! {
                            <Icon icon=lucide::SHIELD_CHECK_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Verified DOCX"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="xlsx" icon=|| view! {
                            <Icon icon=lucide::LINK_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="xlsx" icon=|| view! {
                            <Icon icon=lucide::LINK_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Shared XLSX"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="png" icon=|| view! {
                            <Icon icon=lucide::STAR_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="png" icon=|| view! {
                            <Icon icon=lucide::STAR_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Starred PNG"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="fig" icon=|| view! {
                            <Icon icon=lucide::EYE_OFF_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="fig" icon=|| view! {
                            <Icon icon=lucide::EYE_OFF_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Hidden FIG"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="zip" icon=|| view! {
                            <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="zip" icon=|| view! {
                            <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Uploading ZIP"</span>
            </li>
        </ul>
    }
}
