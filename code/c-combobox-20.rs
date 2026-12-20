use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox20() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true items=["Alex Johnson", "Sarah Chen", "Michael Rodriguez", "Emma Wilson", "David Kim", "Aron Thompson", "James Brown", "Maria Garcia", "Nick Johnson", "Liam Thompson"] default_values=["Aron Thompson", "Liam Thompson", "Emma Wilson"]>
                <ComboboxChips anchor=anchor class="border-none bg-transparent p-0 shadow-none ring-0 focus-within:ring-0">
                    <ComboboxValue each=|value: String| match value.as_str() {
                            "Alex Johnson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[8px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    "Alex Johnson"
                                </ComboboxChip>
                            }.into_any(),
                            "Sarah Chen" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[8px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    "Sarah Chen"
                                </ComboboxChip>
                            }.into_any(),
                            "Michael Rodriguez" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-[8px]">"MR"</AvatarFallback>
                                    </Avatar>
                                    "Michael Rodriguez"
                                </ComboboxChip>
                            }.into_any(),
                            "Emma Wilson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback class="text-[8px]">"EW"</AvatarFallback>
                                    </Avatar>
                                    "Emma Wilson"
                                </ComboboxChip>
                            }.into_any(),
                            "David Kim" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback class="text-[8px]">"DK"</AvatarFallback>
                                    </Avatar>
                                    "David Kim"
                                </ComboboxChip>
                            }.into_any(),
                            "Aron Thompson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                        <AvatarFallback class="text-[8px]">"LT"</AvatarFallback>
                                    </Avatar>
                                    "Aron Thompson"
                                </ComboboxChip>
                            }.into_any(),
                            "James Brown" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                        <AvatarFallback class="text-[8px]">"JB"</AvatarFallback>
                                    </Avatar>
                                    "James Brown"
                                </ComboboxChip>
                            }.into_any(),
                            "Maria Garcia" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback class="text-[8px]">"MG"</AvatarFallback>
                                    </Avatar>
                                    "Maria Garcia"
                                </ComboboxChip>
                            }.into_any(),
                            "Nick Johnson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                        <AvatarFallback class="text-[8px]">"NJ"</AvatarFallback>
                                    </Avatar>
                                    "Nick Johnson"
                                </ComboboxChip>
                            }.into_any(),
                            "Liam Thompson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                        <AvatarFallback class="text-[8px]">"LT"</AvatarFallback>
                                    </Avatar>
                                    "Liam Thompson"
                                </ComboboxChip>
                            }.into_any(),
                            _ => ().into_any(),
                        } />
                    <ComboboxChipsInput attr:placeholder="Add members..." class="bg-transparent" />
                </ComboboxChips>
                <ComboboxContent anchor=anchor class="max-w-(--anchor-width) min-w-(--anchor-width)">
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
