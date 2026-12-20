use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[200px] border">
                <ResizablePanel default_size=25.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Sidebar"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel default_size=75.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Content"</span>
                    </div>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
