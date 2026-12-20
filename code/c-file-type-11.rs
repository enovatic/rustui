use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType11() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-6">
            <figure class="flex flex-col gap-3">
                <ul class="flex flex-wrap gap-3">
                    <li>
                        <FileType r#type="dwg" />
                    </li>
                    <li>
                        <FileType r#type="stl" />
                    </li>
                    <li>
                        <FileType r#type="blend" />
                    </li>
                    <li>
                        <FileType r#type="step" />
                    </li>
                </ul>
                <figcaption class="text-muted-foreground text-sm text-pretty">
                    "An extension outside the built-in table renders on a neutral page, labeled with the extension itself."
                </figcaption>
            </figure>
            <figure class="@container flex flex-col gap-3">
                <ul class="grid gap-3 @[22rem]:grid-cols-2">
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="dwg" class="text-teal-700" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"AutoCAD drawing"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-teal-700"
                            </code>
                        </div>
                    </li>
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="stl" class="text-indigo-600" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"3D print mesh"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-indigo-600"
                            </code>
                        </div>
                    </li>
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="blend" class="text-orange-700" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"Blender scene"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-orange-700"
                            </code>
                        </div>
                    </li>
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="step" class="text-rose-600" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"CAD exchange"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-rose-600"
                            </code>
                        </div>
                    </li>
                </ul>
                <figcaption class="text-muted-foreground text-sm text-pretty">
                    "One "
                    <code class="font-mono">"text-*"</code>
                    " class recolors any type, and the label stays white."
                </figcaption>
            </figure>
        </div>
    }
}
