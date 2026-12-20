use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType4() -> impl IntoView {
    view! {
        <ul class="mx-auto flex max-w-lg flex-wrap justify-center gap-x-1 gap-y-5">
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="archive" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"archive"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="audio" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"audio"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="code" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"code"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="design" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"design"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="document" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"document"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="executable" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"executable"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="folder" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"folder"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="font" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"font"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="image" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"image"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="presentation" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"presentation"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="spreadsheet" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"spreadsheet"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="video" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"video"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="empty" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"empty"</span>
            </li>
        </ul>
    }
}
