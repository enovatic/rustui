use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect18() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="3" items=[("1", "Alex Johnson"), ("2", "Sarah Chen"), ("3", "Michael Rodriguez"), ("4", "Emma Wilson"), ("5", "David Kim"), ("6", "Aron Thompson"), ("7", "James Brown"), ("8", "Maria Garcia"), ("9", "Nick Johnson"), ("10", "Liam Thompson")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback>"AJ"</AvatarFallback>
                                    </Avatar>
                                    <span>"Alex Johnson"</span>
                                </span>
                            }.into_any(),
                            "2" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback>"SC"</AvatarFallback>
                                    </Avatar>
                                    <span>"Sarah Chen"</span>
                                </span>
                            }.into_any(),
                            "3" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback>"MR"</AvatarFallback>
                                    </Avatar>
                                    <span>"Michael Rodriguez"</span>
                                </span>
                            }.into_any(),
                            "4" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback>"EW"</AvatarFallback>
                                    </Avatar>
                                    <span>"Emma Wilson"</span>
                                </span>
                            }.into_any(),
                            "5" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback>"DK"</AvatarFallback>
                                    </Avatar>
                                    <span>"David Kim"</span>
                                </span>
                            }.into_any(),
                            "6" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                        <AvatarFallback>"LT"</AvatarFallback>
                                    </Avatar>
                                    <span>"Aron Thompson"</span>
                                </span>
                            }.into_any(),
                            "7" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                        <AvatarFallback>"JB"</AvatarFallback>
                                    </Avatar>
                                    <span>"James Brown"</span>
                                </span>
                            }.into_any(),
                            "8" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback>"MG"</AvatarFallback>
                                    </Avatar>
                                    <span>"Maria Garcia"</span>
                                </span>
                            }.into_any(),
                            "9" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                        <AvatarFallback>"NJ"</AvatarFallback>
                                    </Avatar>
                                    <span>"Nick Johnson"</span>
                                </span>
                            }.into_any(),
                            "10" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                        <AvatarFallback>"LT"</AvatarFallback>
                                    </Avatar>
                                    <span>"Liam Thompson"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectLabel>"Select a user"</SelectLabel>
                        <SelectItem value="1">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                    <AvatarFallback>"AJ"</AvatarFallback>
                                </Avatar>
                                <span>"Alex Johnson"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="2">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <span>"Sarah Chen"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="3">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                    <AvatarFallback>"MR"</AvatarFallback>
                                </Avatar>
                                <span>"Michael Rodriguez"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="4">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                    <AvatarFallback>"EW"</AvatarFallback>
                                </Avatar>
                                <span>"Emma Wilson"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="5">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <span>"David Kim"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="6">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <span>"Aron Thompson"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="7">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                    <AvatarFallback>"JB"</AvatarFallback>
                                </Avatar>
                                <span>"James Brown"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="8">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                    <AvatarFallback>"MG"</AvatarFallback>
                                </Avatar>
                                <span>"Maria Garcia"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="9">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                    <AvatarFallback>"NJ"</AvatarFallback>
                                </Avatar>
                                <span>"Nick Johnson"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="10">
                            <span class="flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <span>"Liam Thompson"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
