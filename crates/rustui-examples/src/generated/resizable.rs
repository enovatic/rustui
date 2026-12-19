// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/resizable (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CResizable1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Vertical class="rounded-2xl min-h-[300px] border">
                <ResizablePanel default_size=25.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Header"</span>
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

#[component]
pub fn CResizable4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[300px] border">
                <ResizablePanel default_size="50%">
                    <div class="flex h-[200px] items-center justify-center p-6">
                        <span class="font-semibold">"One"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle with_handle=true />
                <ResizablePanel default_size="50%">
                    <ResizablePanelGroup orientation=Orientation::Vertical>
                        <ResizablePanel default_size="25%">
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="font-semibold">"Two"</span>
                            </div>
                        </ResizablePanel>
                        <ResizableHandle with_handle=true />
                        <ResizablePanel default_size="75%">
                            <div class="flex h-full items-center justify-center p-6">
                                <span class="font-semibold">"Three"</span>
                            </div>
                        </ResizablePanel>
                    </ResizablePanelGroup>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}

#[component]
pub fn CResizable5() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[200px] border">
                <ResizablePanel default_size=30.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Sidebar"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle class="before:bg-muted-foreground/25 hover:before:bg-muted-foreground/50 active:before:bg-primary before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-6 before:w-1 before:-translate-x-1/2 before:-translate-y-1/2 before:rounded-full before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:h-8 active:before:h-12 active:before:w-1.5" />
                <ResizablePanel default_size=70.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Content"</span>
                    </div>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}

#[component]
pub fn CResizable6() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[200px] border">
                <ResizablePanel default_size=30.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Sidebar"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle class="before:bg-muted-foreground/20 hover:before:bg-muted-foreground/40 active:before:bg-primary before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-8 before:w-1 before:-translate-x-1/2 before:-translate-y-1/2 before:scale-y-75 before:rounded-full before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:scale-y-100 active:before:h-14 active:before:w-1.5 active:before:scale-y-100" />
                <ResizablePanel default_size=70.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Content"</span>
                    </div>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}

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

#[component]
pub fn CResizable9() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <ResizablePanelGroup orientation=Orientation::Horizontal class="rounded-2xl min-h-[200px] border">
                <ResizablePanel default_size=25.0 min_size=15.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Files"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle class="before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-6 before:w-1 before:-translate-x-1/2 before:-translate-y-1/2 before:rounded-full before:bg-muted-foreground/25 before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:h-10 hover:before:bg-muted-foreground/40 active:before:h-12 active:before:w-1.5 active:before:bg-primary" />
                <ResizablePanel default_size=50.0 min_size=25.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Editor"</span>
                    </div>
                </ResizablePanel>
                <ResizableHandle class="before:pointer-events-none before:absolute before:top-1/2 before:left-1/2 before:z-10 before:h-6 before:w-1 before:-translate-x-1/2 before:-translate-y-1/2 before:rounded-full before:bg-muted-foreground/25 before:transition-all before:duration-300 before:ease-[cubic-bezier(0.32,0.72,0,1)] hover:before:h-10 hover:before:bg-muted-foreground/40 active:before:h-12 active:before:w-1.5 active:before:bg-primary" />
                <ResizablePanel default_size=25.0 min_size=15.0>
                    <div class="flex h-full items-center justify-center p-6">
                        <span class="text-sm font-semibold">"Preview"</span>
                    </div>
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    }
}
