use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup26() -> impl IntoView {
    let selected_user = RwSignal::new(Some("3".to_string()));
    view! {
        <ButtonGroup>
            <Select value=Signal::derive(move || selected_user.get().unwrap_or_default()) on_value_change=move |next: String| selected_user.set(Some(next).filter(|v| !v.is_empty())) items=[("1", "Alex Johnson"), ("2", "Sarah Chen"), ("3", "Michael Rodriguez"), ("4", "Emma Wilson")]>
                <SelectTrigger class="w-40">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Alex Johnson"</span>
                                </span>
                            }.into_any(),
                            "2" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Sarah Chen"</span>
                                </span>
                            }.into_any(),
                            "3" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-[10px]">"MR"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Michael Rodriguez"</span>
                                </span>
                            }.into_any(),
                            "4" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback class="text-[10px]">"EW"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Emma Wilson"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false class="min-w-[200px]">
                    <SelectGroup>
                        <SelectLabel>"Team Members"</SelectLabel>
                        <SelectItem value="1">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                            </Avatar>
                            <span>"Alex Johnson"</span>
                        </SelectItem>
                        <SelectItem value="2">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                            </Avatar>
                            <span>"Sarah Chen"</span>
                        </SelectItem>
                        <SelectItem value="3">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                <AvatarFallback class="text-[10px]">"MR"</AvatarFallback>
                            </Avatar>
                            <span>"Michael Rodriguez"</span>
                        </SelectItem>
                        <SelectItem value="4">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                <AvatarFallback class="text-[10px]">"EW"</AvatarFallback>
                            </Avatar>
                            <span>"Emma Wilson"</span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Add Tag">
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Settings">
                <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
