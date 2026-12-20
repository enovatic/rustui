use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCombobox23() -> impl IntoView {
    let lead = RwSignal::new(Some("No lead".to_string()));
    view! {
        <Field class="max-w-xs">
            <Combobox items=["No lead", "Shuhrat Saipov", "Nadia Karimova", "Bekzod Rakhimov", "Lina Bauer", "Omar Haddad", "Priya Nand", "Kenji Watan", "Ava Sinclair", "Nia Okafor", "Matteo Sosa", "Salma Rahman", "Jonas Meyer"] value=Signal::derive(move || lead.get().unwrap_or_default()) on_value_change=move |next: String| lead.set(Some(next).filter(|v| !v.is_empty())) auto_highlight=true>
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "No lead" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Icon icon=lucide::USER_ICON class=cn!("size-4 shrink-0", "text-muted-foreground") />
                                    <span class="truncate">"No lead"</span>
                                </span>
                            }.into_any(),
                            "Shuhrat Saipov" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Shuhrat Saipov" />
                                        <AvatarFallback class="text-[9px]">"SS"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Shuhrat Saipov"</span>
                                </span>
                            }.into_any(),
                            "Nadia Karimova" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Nadia Karimova" />
                                        <AvatarFallback class="text-[9px]">"NK"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Nadia Karimova"</span>
                                </span>
                            }.into_any(),
                            "Bekzod Rakhimov" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1506794778202-cad84cf45f1d?w=96&h=96&dpr=2&q=80" alt="Bekzod Rakhimov" />
                                        <AvatarFallback class="text-[9px]">"BR"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Bekzod Rakhimov"</span>
                                </span>
                            }.into_any(),
                            "Lina Bauer" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1517841905240-472988babdf9?w=96&h=96&dpr=2&q=80" alt="Lina Bauer" />
                                        <AvatarFallback class="text-[9px]">"LB"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Lina Bauer"</span>
                                </span>
                            }.into_any(),
                            "Omar Haddad" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1504593811423-6dd665756598?w=96&h=96&dpr=2&q=80" alt="Omar Haddad" />
                                        <AvatarFallback class="text-[9px]">"OH"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Omar Haddad"</span>
                                </span>
                            }.into_any(),
                            "Priya Nand" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1488426862026-3ee34a7d66df?w=96&h=96&dpr=2&q=80" alt="Priya Nand" />
                                        <AvatarFallback class="text-[9px]">"PN"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Priya Nand"</span>
                                </span>
                            }.into_any(),
                            "Kenji Watan" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1504257432389-52343af06ae3?w=96&h=96&dpr=2&q=80" alt="Kenji Watan" />
                                        <AvatarFallback class="text-[9px]">"KW"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Kenji Watan"</span>
                                </span>
                            }.into_any(),
                            "Ava Sinclair" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1544005313-94ddf0286df2?w=96&h=96&dpr=2&q=80" alt="Ava Sinclair" />
                                        <AvatarFallback class="text-[9px]">"AS"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Ava Sinclair"</span>
                                </span>
                            }.into_any(),
                            "Nia Okafor" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1531123897727-8f129e1688ce?w=96&h=96&dpr=2&q=80" alt="Nia Okafor" />
                                        <AvatarFallback class="text-[9px]">"NO"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Nia Okafor"</span>
                                </span>
                            }.into_any(),
                            "Matteo Sosa" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1506795660185-2f0c6a1c7f6c?w=96&h=96&dpr=2&q=80" alt="Matteo Sosa" />
                                        <AvatarFallback class="text-[9px]">"MS"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Matteo Sosa"</span>
                                </span>
                            }.into_any(),
                            "Salma Rahman" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1524504388940-b1c1722653e1?w=96&h=96&dpr=2&q=80" alt="Salma Rahman" />
                                        <AvatarFallback class="text-[9px]">"SR"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Salma Rahman"</span>
                                </span>
                            }.into_any(),
                            "Jonas Meyer" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Jonas Meyer" />
                                        <AvatarFallback class="text-[9px]">"JM"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Jonas Meyer"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="text-muted-foreground">"No lead"</span>
                            }.into_any(),
                        } placeholder="No lead" />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Select lead" class="mb-1" />
                    <ComboboxEmpty>"No team members found."</ComboboxEmpty>
                    <ComboboxList filter=false>
                        <ComboboxItem value="No lead">
                            <span class="flex min-w-0 items-center gap-2">
                                <Icon icon=lucide::USER_ICON class=cn!("size-4 shrink-0", "text-muted-foreground") />
                                <span class="truncate">"No lead"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxGroup items=["Shuhrat Saipov", "Nadia Karimova", "Bekzod Rakhimov", "Lina Bauer", "Omar Haddad", "Priya Nand", "Kenji Watan", "Ava Sinclair", "Nia Okafor", "Matteo Sosa", "Salma Rahman", "Jonas Meyer"]>
                            <ComboboxLabel>"Team members"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="Shuhrat Saipov">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Shuhrat Saipov" />
                                                <AvatarFallback class="text-[9px]">"SS"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Shuhrat Saipov"</span>
                                                <span class="text-muted-foreground font-normal">"(You)"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Nadia Karimova">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Nadia Karimova" />
                                                <AvatarFallback class="text-[9px]">"NK"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Nadia Karimova"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Bekzod Rakhimov">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1506794778202-cad84cf45f1d?w=96&h=96&dpr=2&q=80" alt="Bekzod Rakhimov" />
                                                <AvatarFallback class="text-[9px]">"BR"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Bekzod Rakhimov"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Lina Bauer">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1517841905240-472988babdf9?w=96&h=96&dpr=2&q=80" alt="Lina Bauer" />
                                                <AvatarFallback class="text-[9px]">"LB"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Lina Bauer"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Omar Haddad">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1504593811423-6dd665756598?w=96&h=96&dpr=2&q=80" alt="Omar Haddad" />
                                                <AvatarFallback class="text-[9px]">"OH"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Omar Haddad"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Priya Nand">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1488426862026-3ee34a7d66df?w=96&h=96&dpr=2&q=80" alt="Priya Nand" />
                                                <AvatarFallback class="text-[9px]">"PN"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Priya Nand"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Kenji Watan">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1504257432389-52343af06ae3?w=96&h=96&dpr=2&q=80" alt="Kenji Watan" />
                                                <AvatarFallback class="text-[9px]">"KW"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Kenji Watan"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Ava Sinclair">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1544005313-94ddf0286df2?w=96&h=96&dpr=2&q=80" alt="Ava Sinclair" />
                                                <AvatarFallback class="text-[9px]">"AS"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Ava Sinclair"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Nia Okafor">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1531123897727-8f129e1688ce?w=96&h=96&dpr=2&q=80" alt="Nia Okafor" />
                                                <AvatarFallback class="text-[9px]">"NO"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Nia Okafor"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Matteo Sosa">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1506795660185-2f0c6a1c7f6c?w=96&h=96&dpr=2&q=80" alt="Matteo Sosa" />
                                                <AvatarFallback class="text-[9px]">"MS"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Matteo Sosa"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Salma Rahman">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1524504388940-b1c1722653e1?w=96&h=96&dpr=2&q=80" alt="Salma Rahman" />
                                                <AvatarFallback class="text-[9px]">"SR"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Salma Rahman"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Jonas Meyer">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Jonas Meyer" />
                                                <AvatarFallback class="text-[9px]">"JM"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Jonas Meyer"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                            </ComboboxCollection>
                        </ComboboxGroup>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
