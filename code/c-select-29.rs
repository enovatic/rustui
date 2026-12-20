use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect29() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="sarah" items=[("sarah", "Sarah Chen"), ("alex", "Alex Kim"), ("maria", "Maria Garcia"), ("james", "James Wilson")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "sarah" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    <span>"Sarah Chen"</span>
                                </span>
                            }.into_any(),
                            "alex" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Kim" />
                                        <AvatarFallback class="text-[10px]">"AK"</AvatarFallback>
                                    </Avatar>
                                    <span>"Alex Kim"</span>
                                </span>
                            }.into_any(),
                            "maria" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback class="text-[10px]">"MG"</AvatarFallback>
                                    </Avatar>
                                    <span>"Maria Garcia"</span>
                                </span>
                            }.into_any(),
                            "james" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Wilson" />
                                        <AvatarFallback class="text-[10px]">"JW"</AvatarFallback>
                                    </Avatar>
                                    <span>"James Wilson"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectLabel>"Assign to"</SelectLabel>
                        <SelectItem value="sarah">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback class="text-xs">"SC"</AvatarFallback>
                                </Avatar>
                                <span>"Sarah Chen"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="alex">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Kim" />
                                    <AvatarFallback class="text-xs">"AK"</AvatarFallback>
                                </Avatar>
                                <span>"Alex Kim"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="maria">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                    <AvatarFallback class="text-xs">"MG"</AvatarFallback>
                                </Avatar>
                                <span>"Maria Garcia"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="james">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Wilson" />
                                    <AvatarFallback class="text-xs">"JW"</AvatarFallback>
                                </Avatar>
                                <span>"James Wilson"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
