use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CFileType15() -> impl IntoView {
    view! {
        <div class="@container mx-auto w-full max-w-lg">
            <ul aria-label="Repository files" class="grid gap-x-6 gap-y-3 @md:grid-cols-2">
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type(".env.local") />
                    <span class="truncate text-sm" title=".env.local">".env.local"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type(".gitignore") />
                    <span class="truncate text-sm" title=".gitignore">".gitignore"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type(".dockerignore") />
                    <span class="truncate text-sm" title=".dockerignore">".dockerignore"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("Dockerfile") />
                    <span class="truncate text-sm" title="Dockerfile">"Dockerfile"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("Makefile") />
                    <span class="truncate text-sm" title="Makefile">"Makefile"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("wrangler.toml") />
                    <span class="truncate text-sm" title="wrangler.toml">"wrangler.toml"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("schema.prisma") />
                    <span class="truncate text-sm" title="schema.prisma">"schema.prisma"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("main.tf") />
                    <span class="truncate text-sm" title="main.tf">"main.tf"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("App.vue") />
                    <span class="truncate text-sm" title="App.vue">"App.vue"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("schema.graphql") />
                    <span class="truncate text-sm" title="schema.graphql">"schema.graphql"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("train.ipynb") />
                    <span class="truncate text-sm" title="train.ipynb">"train.ipynb"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("model.safetensors") />
                    <span class="truncate text-sm" title="model.safetensors">"model.safetensors"</span>
                </li>
            </ul>
        </div>
    }
}
