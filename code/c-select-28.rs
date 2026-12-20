use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect28() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a timezone"), ("est", "EST (UTC-5)"), ("cst", "CST (UTC-6)"), ("pst", "PST (UTC-8)"), ("gmt", "GMT (UTC+0)"), ("cet", "CET (UTC+1)"), ("ist", "IST (UTC+5:30)"), ("jst", "JST (UTC+9)")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectLabel>"Americas"</SelectLabel>
                        <SelectItem value="est">
                            <span class="flex items-center justify-between gap-3">
                                <span>"EST"</span>
                                <span class="text-muted-foreground text-xs">"UTC-5"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="cst">
                            <span class="flex items-center justify-between gap-3">
                                <span>"CST"</span>
                                <span class="text-muted-foreground text-xs">"UTC-6"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="pst">
                            <span class="flex items-center justify-between gap-3">
                                <span>"PST"</span>
                                <span class="text-muted-foreground text-xs">"UTC-8"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Europe"</SelectLabel>
                        <SelectItem value="gmt">
                            <span class="flex items-center justify-between gap-3">
                                <span>"GMT"</span>
                                <span class="text-muted-foreground text-xs">"UTC+0"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="cet">
                            <span class="flex items-center justify-between gap-3">
                                <span>"CET"</span>
                                <span class="text-muted-foreground text-xs">"UTC+1"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Asia"</SelectLabel>
                        <SelectItem value="ist">
                            <span class="flex items-center justify-between gap-3">
                                <span>"IST"</span>
                                <span class="text-muted-foreground text-xs">"UTC+5:30"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="jst">
                            <span class="flex items-center justify-between gap-3">
                                <span>"JST"</span>
                                <span class="text-muted-foreground text-xs">"UTC+9"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
