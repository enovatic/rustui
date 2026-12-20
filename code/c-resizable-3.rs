use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[300px] border">
                <ResizablePanel default_size=40.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Side"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel default_size=60.0>
                    <ResizablePanelGroup orientation=Orientation::Vertical>
                        <ResizablePanel default_size=30.0>
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="text-sm font-semibold">"Top"</span>
                            </div>
                        </ResizablePanel>
                        <ResizableHandle />
                        <ResizablePanel default_size=70.0>
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="text-sm font-semibold">"Bottom"</span>
                            </div>
                        </ResizablePanel>
                    </ResizablePanelGroup>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
