use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable7() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[200px] border">
                <ResizablePanel default_size=35.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Panel A"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle class="active:bg-primary/20 before:bg-muted-foreground/20 hover:before:bg-muted-foreground/40 active:before:bg-primary transition-colors duration-200 before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-6 before:w-1 before:-translate-x-1/2 before:-translate-y-1/2 before:rounded-full before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:h-10 hover:before:w-1.5 active:before:h-20 active:before:w-1.5" />
                <ResizablePanel default_size=65.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Panel B"</span>
                    </div>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
