use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox16() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Alex Johnson", "Sarah Chen", "Michael Rodriguez", "Emma Wilson", "David Kim", "Aron Thompson", "James Brown", "Maria Garcia", "Nick Johnson", "Liam Thompson"] default_value="Alex Johnson">
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "Alex Johnson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback>"AJ"</AvatarFallback>
                                    </Avatar>
                                    <span>"Alex Johnson"</span>
                                </span>
                            }.into_any(),
                            "Sarah Chen" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback>"SC"</AvatarFallback>
                                    </Avatar>
                                    <span>"Sarah Chen"</span>
                                </span>
                            }.into_any(),
                            "Michael Rodriguez" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback>"MR"</AvatarFallback>
                                    </Avatar>
                                    <span>"Michael Rodriguez"</span>
                                </span>
                            }.into_any(),
                            "Emma Wilson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback>"EW"</AvatarFallback>
                                    </Avatar>
                                    <span>"Emma Wilson"</span>
                                </span>
                            }.into_any(),
                            "David Kim" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback>"DK"</AvatarFallback>
                                    </Avatar>
                                    <span>"David Kim"</span>
                                </span>
                            }.into_any(),
                            "Aron Thompson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                        <AvatarFallback>"LT"</AvatarFallback>
                                    </Avatar>
                                    <span>"Aron Thompson"</span>
                                </span>
                            }.into_any(),
                            "James Brown" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                        <AvatarFallback>"JB"</AvatarFallback>
                                    </Avatar>
                                    <span>"James Brown"</span>
                                </span>
                            }.into_any(),
                            "Maria Garcia" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback>"MG"</AvatarFallback>
                                    </Avatar>
                                    <span>"Maria Garcia"</span>
                                </span>
                            }.into_any(),
                            "Nick Johnson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                        <AvatarFallback>"NJ"</AvatarFallback>
                                    </Avatar>
                                    <span>"Nick Johnson"</span>
                                </span>
                            }.into_any(),
                            "Liam Thompson" => view! {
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
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Search members..." />
                    <ComboboxEmpty>"No members found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Alex Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                    <AvatarFallback>"AJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Alex Johnson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Sarah Chen">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Sarah Chen"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Michael Rodriguez">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                    <AvatarFallback>"MR"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Michael Rodriguez"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Emma Wilson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                    <AvatarFallback>"EW"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Emma Wilson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="David Kim">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"David Kim"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Aron Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Aron Thompson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="James Brown">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                    <AvatarFallback>"JB"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"James Brown"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Maria Garcia">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                    <AvatarFallback>"MG"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Maria Garcia"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Nick Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                    <AvatarFallback>"NJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Nick Johnson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Liam Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Liam Thompson"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
