// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/scroll-area (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CScrollArea1() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-72 w-48 border">
            <div class="p-4">
                <h4 class="mb-4 text-sm leading-none font-medium">"Releases"</h4>
                <div class="flex flex-col divide-y">
                    <div class="py-2 text-sm">"v1.2.0-beta.30"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.29"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.28"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.27"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.26"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.25"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.24"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.23"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.22"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.21"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.20"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.19"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.18"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.17"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.16"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.15"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.14"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.13"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.12"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.11"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.10"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.9"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.8"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.7"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.6"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.5"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.4"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.3"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.2"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.1"</div>
                </div>
            </div>
        </ScrollArea>
    }
}

#[component]
pub fn CScrollArea2() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-auto max-w-96 border">
            <div class="flex w-max gap-4 p-4">
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=1" alt="Image 1" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=2" alt="Image 2" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=3" alt="Image 3" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=4" alt="Image 4" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=5" alt="Image 5" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=6" alt="Image 6" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=7" alt="Image 7" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=8" alt="Image 8" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=9" alt="Image 9" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=10" alt="Image 10" class="h-full w-full object-cover" />
                </div>
            </div>
            <ScrollBar orientation=Orientation::Horizontal />
        </ScrollArea>
    }
}

#[component]
pub fn CScrollArea3() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-76 max-w-96 border">
            <div class="min-w-[600px]">
                <table class="w-full">
                    <thead>
                        <tr class="bg-muted/50 border-b">
                            <th class="p-3 text-left text-sm font-medium">"Plan"</th>
                            <th class="min-w-36 p-3 text-right text-sm font-medium">"Price"</th>
                            <th class="min-w-36 p-3 text-center text-sm font-medium">"Storage"</th>
                            <th class="min-w-36 p-3 text-center text-sm font-medium">"Users"</th>
                            <th class="min-w-36 p-3 text-center text-sm font-medium">"Support"</th>
                            <th class="min-w-36 p-3 text-center text-sm font-medium">"API Access"</th>
                            <th class="min-w-36 p-3 text-center text-sm font-medium">"Backups"</th>
                            <th class="min-w-36 p-3 text-center text-sm font-medium">"Analytics"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Starter"</td>
                            <td class="p-3 text-right text-sm">"$9/mo"</td>
                            <td class="p-3 text-center text-sm">"10GB"</td>
                            <td class="p-3 text-center text-sm">"1"</td>
                            <td class="p-3 text-center text-sm">"Email"</td>
                            <td class="p-3 text-center text-sm">"Limited"</td>
                            <td class="p-3 text-center text-sm">"Weekly"</td>
                            <td class="p-3 text-center text-sm">"Basic"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Professional"</td>
                            <td class="p-3 text-right text-sm">"$29/mo"</td>
                            <td class="p-3 text-center text-sm">"100GB"</td>
                            <td class="p-3 text-center text-sm">"5"</td>
                            <td class="p-3 text-center text-sm">"Priority"</td>
                            <td class="p-3 text-center text-sm">"Standard"</td>
                            <td class="p-3 text-center text-sm">"Daily"</td>
                            <td class="p-3 text-center text-sm">"Advanced"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Business"</td>
                            <td class="p-3 text-right text-sm">"$99/mo"</td>
                            <td class="p-3 text-center text-sm">"500GB"</td>
                            <td class="p-3 text-center text-sm">"20"</td>
                            <td class="p-3 text-center text-sm">"24/7"</td>
                            <td class="p-3 text-center text-sm">"Full"</td>
                            <td class="p-3 text-center text-sm">"Real-time"</td>
                            <td class="p-3 text-center text-sm">"Premium"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Enterprise"</td>
                            <td class="p-3 text-right text-sm">"$299/mo"</td>
                            <td class="p-3 text-center text-sm">"2TB"</td>
                            <td class="p-3 text-center text-sm">"Unlimited"</td>
                            <td class="p-3 text-center text-sm">"Dedicated"</td>
                            <td class="p-3 text-center text-sm">"Custom"</td>
                            <td class="p-3 text-center text-sm">"Continuous"</td>
                            <td class="p-3 text-center text-sm">"Enterprise"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Basic"</td>
                            <td class="p-3 text-right text-sm">"$5/mo"</td>
                            <td class="p-3 text-center text-sm">"5GB"</td>
                            <td class="p-3 text-center text-sm">"1"</td>
                            <td class="p-3 text-center text-sm">"Community"</td>
                            <td class="p-3 text-center text-sm">"None"</td>
                            <td class="p-3 text-center text-sm">"Monthly"</td>
                            <td class="p-3 text-center text-sm">"None"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Team"</td>
                            <td class="p-3 text-right text-sm">"$49/mo"</td>
                            <td class="p-3 text-center text-sm">"250GB"</td>
                            <td class="p-3 text-center text-sm">"10"</td>
                            <td class="p-3 text-center text-sm">"Business Hours"</td>
                            <td class="p-3 text-center text-sm">"Standard"</td>
                            <td class="p-3 text-center text-sm">"Daily"</td>
                            <td class="p-3 text-center text-sm">"Standard"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Premium"</td>
                            <td class="p-3 text-right text-sm">"$149/mo"</td>
                            <td class="p-3 text-center text-sm">"1TB"</td>
                            <td class="p-3 text-center text-sm">"50"</td>
                            <td class="p-3 text-center text-sm">"24/7"</td>
                            <td class="p-3 text-center text-sm">"Full"</td>
                            <td class="p-3 text-center text-sm">"Real-time"</td>
                            <td class="p-3 text-center text-sm">"Premium"</td>
                        </tr>
                        <tr class="hover:bg-muted/30 border-b last:border-0">
                            <td class="p-3 text-sm font-medium">"Ultimate"</td>
                            <td class="p-3 text-right text-sm">"$499/mo"</td>
                            <td class="p-3 text-center text-sm">"5TB"</td>
                            <td class="p-3 text-center text-sm">"Unlimited"</td>
                            <td class="p-3 text-center text-sm">"Dedicated"</td>
                            <td class="p-3 text-center text-sm">"Custom"</td>
                            <td class="p-3 text-center text-sm">"Continuous"</td>
                            <td class="p-3 text-center text-sm">"Enterprise"</td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <ScrollBar orientation=Orientation::Horizontal />
        </ScrollArea>
    }
}

#[component]
pub fn CScrollArea4() -> impl IntoView {
    view! {
        <ScrollArea class=cn!("rounded-2xl h-72 w-48 border", "**:data-[slot=scroll-area-thumb]:bg-foreground/15 **:data-[slot=scroll-area-thumb]:rounded-full", "**:data-[slot=scroll-area-viewport]:mask-t-from-[calc(100%-min(var(--fade-size),var(--scroll-area-overflow-y-start)))]", "**:data-[slot=scroll-area-viewport]:mask-r-from-[calc(100%-min(var(--fade-size),var(--scroll-area-overflow-x-end)))]", "**:data-[slot=scroll-area-viewport]:mask-b-from-[calc(100%-min(var(--fade-size),var(--scroll-area-overflow-y-end)))]", "**:data-[slot=scroll-area-viewport]:mask-l-from-[calc(100%-min(var(--fade-size),var(--scroll-area-overflow-x-start)))]", "**:data-[slot=scroll-area-viewport]:[--fade-size:1.5rem]")>
            <div class="flex w-max flex-col gap-4 p-4">
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=1" alt="Image 1" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=2" alt="Image 2" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=3" alt="Image 3" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=4" alt="Image 4" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=5" alt="Image 5" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=6" alt="Image 6" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=7" alt="Image 7" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=8" alt="Image 8" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=9" alt="Image 9" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=10" alt="Image 10" class="h-full w-full object-cover" />
                </div>
            </div>
        </ScrollArea>
    }
}

#[component]
pub fn CScrollArea5() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-72 w-56 border data-has-overflow-x:py-2.5 data-has-overflow-y:px-2.5">
            <div class="flex w-full flex-col items-center gap-4 py-2">
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=1" alt="Image 1" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=2" alt="Image 2" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=3" alt="Image 3" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=4" alt="Image 4" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=5" alt="Image 5" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=6" alt="Image 6" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=7" alt="Image 7" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=8" alt="Image 8" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=9" alt="Image 9" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=10" alt="Image 10" class="h-full w-full object-cover" />
                </div>
            </div>
        </ScrollArea>
    }
}
