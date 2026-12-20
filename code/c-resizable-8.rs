use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable8() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[300px] border">
                <ResizablePanel default_size=30.0 min_size=15.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Nav"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle class="before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-6 before:w-1 before:-translate-x-1/2 before:-translate-y-1/2 before:rounded-full before:bg-muted-foreground/25 before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:h-10 hover:before:bg-muted-foreground/40 active:before:h-12 active:before:w-1.5 active:before:bg-primary" />
                <ResizablePanel default_size=70.0>
                    <ResizablePanelGroup orientation=Orientation::Vertical>
                        <ResizablePanel default_size=25.0>
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="text-sm font-semibold">"Toolbar"</span>
                            </div>
                        </ResizablePanel>
                        <ResizableHandle class="before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-1 before:w-6 before:-translate-x-1/2 before:-translate-y-1/2 before:rounded-full before:bg-muted-foreground/25 before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:w-10 hover:before:bg-muted-foreground/40 active:before:h-1.5 active:before:w-12 active:before:bg-primary" />
                        <ResizablePanel default_size=75.0>
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="text-sm font-semibold">"Editor"</span>
                            </div>
                        </ResizablePanel>
                    </ResizablePanelGroup>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
