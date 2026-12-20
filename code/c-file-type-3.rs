use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-fit items-end gap-6">
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Mini />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"mini"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "18"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Xs />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"xs"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "24"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Sm />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"sm"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "32"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Default />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"default"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "40"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Lg />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"lg"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "48"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Xl />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"xl"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "56"
                        {"px"}
                    </span>
                </span>
            </div>
        </div>
    }
}
