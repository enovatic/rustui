use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType14() -> impl IntoView {
    view! {
        <ul class="mx-auto grid w-full max-w-md gap-4">
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="pdf" label_class="rounded-full" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Pill"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">"rounded-full"</code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="docx" label_class="bg-background ring-1 ring-current ring-inset *:text-current" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Outline"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "bg-background ring-1 ring-current ring-inset *:text-current"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="xlsx" label_class="bg-foreground *:text-background" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Inverted"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "bg-foreground *:text-background"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="json" label_class="font-mono font-semibold" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Monospace"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "font-mono font-semibold"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="docx" label="DRAFT" label_class="bg-amber-400 *:text-amber-950" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Custom text"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "bg-amber-400 *:text-amber-950"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="pdf" label="NEW" label_class="text-[length:30cqw] font-bold tracking-wide" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Larger"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "text-[length:30cqw] font-bold tracking-wide"
                    </code>
                </div>
            </li>
        </ul>
    }
}
