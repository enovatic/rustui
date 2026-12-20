use leptos::prelude::*;
use rustui::*;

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
