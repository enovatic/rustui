// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/select (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSelect1() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect2() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="" items=[("", "Select an option"), ("dashboard", "Dashboard"), ("activity", "Activity"), ("security", "Security"), ("settings", "Settings")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "dashboard" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="text-muted-foreground size-4" />
                                    <span>"Dashboard"</span>
                                </span>
                            }.into_any(),
                            "activity" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::ACTIVITY_ICON class="text-muted-foreground size-4" />
                                    <span>"Activity"</span>
                                </span>
                            }.into_any(),
                            "security" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::SHIELD_ICON class="text-muted-foreground size-4" />
                                    <span>"Security"</span>
                                </span>
                            }.into_any(),
                            "settings" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                                    <span>"Settings"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::SCAN_ICON class="text-muted-foreground size-4" />
                                    <span>"Select an option"</span>
                                </span>
                            }.into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="dashboard">
                            <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="text-muted-foreground size-4" />
                            "Dashboard"
                        </SelectItem>
                        <SelectItem value="activity">
                            <Icon icon=lucide::ACTIVITY_ICON class="text-muted-foreground size-4" />
                            "Activity"
                        </SelectItem>
                        <SelectItem value="security">
                            <Icon icon=lucide::SHIELD_ICON class="text-muted-foreground size-4" />
                            "Security"
                        </SelectItem>
                        <SelectItem value="settings">
                            <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                            "Settings"
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect3() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select an option"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("carrot", "Carrot"), ("broccoli", "Broccoli"), ("spinach", "Spinach")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectLabel>"Fruits"</SelectLabel>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Vegetables"</SelectLabel>
                        <SelectItem value="carrot">"Carrot"</SelectItem>
                        <SelectItem value="broccoli">"Broccoli"</SelectItem>
                        <SelectItem value="spinach">"Spinach"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select an item"), ("item-0", "Item 0"), ("item-1", "Item 1"), ("item-2", "Item 2"), ("item-3", "Item 3"), ("item-4", "Item 4"), ("item-5", "Item 5"), ("item-6", "Item 6"), ("item-7", "Item 7"), ("item-8", "Item 8"), ("item-9", "Item 9"), ("item-10", "Item 10"), ("item-11", "Item 11"), ("item-12", "Item 12"), ("item-13", "Item 13"), ("item-14", "Item 14"), ("item-15", "Item 15"), ("item-16", "Item 16"), ("item-17", "Item 17"), ("item-18", "Item 18"), ("item-19", "Item 19"), ("item-20", "Item 20"), ("item-21", "Item 21"), ("item-22", "Item 22"), ("item-23", "Item 23"), ("item-24", "Item 24"), ("item-25", "Item 25"), ("item-26", "Item 26"), ("item-27", "Item 27"), ("item-28", "Item 28"), ("item-29", "Item 29"), ("item-30", "Item 30"), ("item-31", "Item 31"), ("item-32", "Item 32"), ("item-33", "Item 33"), ("item-34", "Item 34"), ("item-35", "Item 35"), ("item-36", "Item 36"), ("item-37", "Item 37"), ("item-38", "Item 38"), ("item-39", "Item 39"), ("item-40", "Item 40"), ("item-41", "Item 41"), ("item-42", "Item 42"), ("item-43", "Item 43"), ("item-44", "Item 44"), ("item-45", "Item 45"), ("item-46", "Item 46"), ("item-47", "Item 47"), ("item-48", "Item 48"), ("item-49", "Item 49"), ("item-50", "Item 50"), ("item-51", "Item 51"), ("item-52", "Item 52"), ("item-53", "Item 53"), ("item-54", "Item 54"), ("item-55", "Item 55"), ("item-56", "Item 56"), ("item-57", "Item 57"), ("item-58", "Item 58"), ("item-59", "Item 59"), ("item-60", "Item 60"), ("item-61", "Item 61"), ("item-62", "Item 62"), ("item-63", "Item 63"), ("item-64", "Item 64"), ("item-65", "Item 65"), ("item-66", "Item 66"), ("item-67", "Item 67"), ("item-68", "Item 68"), ("item-69", "Item 69"), ("item-70", "Item 70"), ("item-71", "Item 71"), ("item-72", "Item 72"), ("item-73", "Item 73"), ("item-74", "Item 74"), ("item-75", "Item 75"), ("item-76", "Item 76"), ("item-77", "Item 77"), ("item-78", "Item 78"), ("item-79", "Item 79"), ("item-80", "Item 80"), ("item-81", "Item 81"), ("item-82", "Item 82"), ("item-83", "Item 83"), ("item-84", "Item 84"), ("item-85", "Item 85"), ("item-86", "Item 86"), ("item-87", "Item 87"), ("item-88", "Item 88"), ("item-89", "Item 89"), ("item-90", "Item 90"), ("item-91", "Item 91"), ("item-92", "Item 92"), ("item-93", "Item 93"), ("item-94", "Item 94"), ("item-95", "Item 95"), ("item-96", "Item 96"), ("item-97", "Item 97"), ("item-98", "Item 98"), ("item-99", "Item 99")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        <SelectItem>"Select an item"</SelectItem>
                        <SelectItem value="item-0">"Item 0"</SelectItem>
                        <SelectItem value="item-1">"Item 1"</SelectItem>
                        <SelectItem value="item-2">"Item 2"</SelectItem>
                        <SelectItem value="item-3">"Item 3"</SelectItem>
                        <SelectItem value="item-4">"Item 4"</SelectItem>
                        <SelectItem value="item-5">"Item 5"</SelectItem>
                        <SelectItem value="item-6">"Item 6"</SelectItem>
                        <SelectItem value="item-7">"Item 7"</SelectItem>
                        <SelectItem value="item-8">"Item 8"</SelectItem>
                        <SelectItem value="item-9">"Item 9"</SelectItem>
                        <SelectItem value="item-10">"Item 10"</SelectItem>
                        <SelectItem value="item-11">"Item 11"</SelectItem>
                        <SelectItem value="item-12">"Item 12"</SelectItem>
                        <SelectItem value="item-13">"Item 13"</SelectItem>
                        <SelectItem value="item-14">"Item 14"</SelectItem>
                        <SelectItem value="item-15">"Item 15"</SelectItem>
                        <SelectItem value="item-16">"Item 16"</SelectItem>
                        <SelectItem value="item-17">"Item 17"</SelectItem>
                        <SelectItem value="item-18">"Item 18"</SelectItem>
                        <SelectItem value="item-19">"Item 19"</SelectItem>
                        <SelectItem value="item-20">"Item 20"</SelectItem>
                        <SelectItem value="item-21">"Item 21"</SelectItem>
                        <SelectItem value="item-22">"Item 22"</SelectItem>
                        <SelectItem value="item-23">"Item 23"</SelectItem>
                        <SelectItem value="item-24">"Item 24"</SelectItem>
                        <SelectItem value="item-25">"Item 25"</SelectItem>
                        <SelectItem value="item-26">"Item 26"</SelectItem>
                        <SelectItem value="item-27">"Item 27"</SelectItem>
                        <SelectItem value="item-28">"Item 28"</SelectItem>
                        <SelectItem value="item-29">"Item 29"</SelectItem>
                        <SelectItem value="item-30">"Item 30"</SelectItem>
                        <SelectItem value="item-31">"Item 31"</SelectItem>
                        <SelectItem value="item-32">"Item 32"</SelectItem>
                        <SelectItem value="item-33">"Item 33"</SelectItem>
                        <SelectItem value="item-34">"Item 34"</SelectItem>
                        <SelectItem value="item-35">"Item 35"</SelectItem>
                        <SelectItem value="item-36">"Item 36"</SelectItem>
                        <SelectItem value="item-37">"Item 37"</SelectItem>
                        <SelectItem value="item-38">"Item 38"</SelectItem>
                        <SelectItem value="item-39">"Item 39"</SelectItem>
                        <SelectItem value="item-40">"Item 40"</SelectItem>
                        <SelectItem value="item-41">"Item 41"</SelectItem>
                        <SelectItem value="item-42">"Item 42"</SelectItem>
                        <SelectItem value="item-43">"Item 43"</SelectItem>
                        <SelectItem value="item-44">"Item 44"</SelectItem>
                        <SelectItem value="item-45">"Item 45"</SelectItem>
                        <SelectItem value="item-46">"Item 46"</SelectItem>
                        <SelectItem value="item-47">"Item 47"</SelectItem>
                        <SelectItem value="item-48">"Item 48"</SelectItem>
                        <SelectItem value="item-49">"Item 49"</SelectItem>
                        <SelectItem value="item-50">"Item 50"</SelectItem>
                        <SelectItem value="item-51">"Item 51"</SelectItem>
                        <SelectItem value="item-52">"Item 52"</SelectItem>
                        <SelectItem value="item-53">"Item 53"</SelectItem>
                        <SelectItem value="item-54">"Item 54"</SelectItem>
                        <SelectItem value="item-55">"Item 55"</SelectItem>
                        <SelectItem value="item-56">"Item 56"</SelectItem>
                        <SelectItem value="item-57">"Item 57"</SelectItem>
                        <SelectItem value="item-58">"Item 58"</SelectItem>
                        <SelectItem value="item-59">"Item 59"</SelectItem>
                        <SelectItem value="item-60">"Item 60"</SelectItem>
                        <SelectItem value="item-61">"Item 61"</SelectItem>
                        <SelectItem value="item-62">"Item 62"</SelectItem>
                        <SelectItem value="item-63">"Item 63"</SelectItem>
                        <SelectItem value="item-64">"Item 64"</SelectItem>
                        <SelectItem value="item-65">"Item 65"</SelectItem>
                        <SelectItem value="item-66">"Item 66"</SelectItem>
                        <SelectItem value="item-67">"Item 67"</SelectItem>
                        <SelectItem value="item-68">"Item 68"</SelectItem>
                        <SelectItem value="item-69">"Item 69"</SelectItem>
                        <SelectItem value="item-70">"Item 70"</SelectItem>
                        <SelectItem value="item-71">"Item 71"</SelectItem>
                        <SelectItem value="item-72">"Item 72"</SelectItem>
                        <SelectItem value="item-73">"Item 73"</SelectItem>
                        <SelectItem value="item-74">"Item 74"</SelectItem>
                        <SelectItem value="item-75">"Item 75"</SelectItem>
                        <SelectItem value="item-76">"Item 76"</SelectItem>
                        <SelectItem value="item-77">"Item 77"</SelectItem>
                        <SelectItem value="item-78">"Item 78"</SelectItem>
                        <SelectItem value="item-79">"Item 79"</SelectItem>
                        <SelectItem value="item-80">"Item 80"</SelectItem>
                        <SelectItem value="item-81">"Item 81"</SelectItem>
                        <SelectItem value="item-82">"Item 82"</SelectItem>
                        <SelectItem value="item-83">"Item 83"</SelectItem>
                        <SelectItem value="item-84">"Item 84"</SelectItem>
                        <SelectItem value="item-85">"Item 85"</SelectItem>
                        <SelectItem value="item-86">"Item 86"</SelectItem>
                        <SelectItem value="item-87">"Item 87"</SelectItem>
                        <SelectItem value="item-88">"Item 88"</SelectItem>
                        <SelectItem value="item-89">"Item 89"</SelectItem>
                        <SelectItem value="item-90">"Item 90"</SelectItem>
                        <SelectItem value="item-91">"Item 91"</SelectItem>
                        <SelectItem value="item-92">"Item 92"</SelectItem>
                        <SelectItem value="item-93">"Item 93"</SelectItem>
                        <SelectItem value="item-94">"Item 94"</SelectItem>
                        <SelectItem value="item-95">"Item 95"</SelectItem>
                        <SelectItem value="item-96">"Item 96"</SelectItem>
                        <SelectItem value="item-97">"Item 97"</SelectItem>
                        <SelectItem value="item-98">"Item 98"</SelectItem>
                        <SelectItem value="item-99">"Item 99"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry")]>
                <SelectTrigger size=SelectSize::Sm>
                    <SelectValue placeholder="Select a fruit" />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect6() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("Starter", "Starter"), ("Professional", "Professional"), ("Enterprise", "Enterprise")] default_value="Starter">
                <SelectTrigger class="h-auto! w-full">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "Starter" => view! {
                                <Item size=ItemSize::Xs class="w-full p-0">
                                    <ItemContent class="gap-0">
                                        <ItemTitle>"Starter"</ItemTitle>
                                        <ItemDescription class="text-xs">
                                            "Perfect for individuals getting started."
                                        </ItemDescription>
                                    </ItemContent>
                                </Item>
                            }.into_any(),
                            "Professional" => view! {
                                <Item size=ItemSize::Xs class="w-full p-0">
                                    <ItemContent class="gap-0">
                                        <ItemTitle>"Professional"</ItemTitle>
                                        <ItemDescription class="text-xs">
                                            "Ideal for growing teams and businesses."
                                        </ItemDescription>
                                    </ItemContent>
                                </Item>
                            }.into_any(),
                            "Enterprise" => view! {
                                <Item size=ItemSize::Xs class="w-full p-0">
                                    <ItemContent class="gap-0">
                                        <ItemTitle>"Enterprise"</ItemTitle>
                                        <ItemDescription class="text-xs">
                                            "Advanced features for large organizations."
                                        </ItemDescription>
                                    </ItemContent>
                                </Item>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="Starter">
                            <Item size=ItemSize::Xs class="w-full p-0">
                                <ItemContent class="gap-0">
                                    <ItemTitle>"Starter"</ItemTitle>
                                    <ItemDescription class="text-xs">
                                        "Perfect for individuals getting started."
                                    </ItemDescription>
                                </ItemContent>
                            </Item>
                        </SelectItem>
                        <SelectItem value="Professional">
                            <Item size=ItemSize::Xs class="w-full p-0">
                                <ItemContent class="gap-0">
                                    <ItemTitle>"Professional"</ItemTitle>
                                    <ItemDescription class="text-xs">
                                        "Ideal for growing teams and businesses."
                                    </ItemDescription>
                                </ItemContent>
                            </Item>
                        </SelectItem>
                        <SelectItem value="Enterprise">
                            <Item size=ItemSize::Xs class="w-full p-0">
                                <ItemContent class="gap-0">
                                    <ItemTitle>"Enterprise"</ItemTitle>
                                    <ItemDescription class="text-xs">
                                        "Advanced features for large organizations."
                                    </ItemDescription>
                                </ItemContent>
                            </Item>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect7() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes" disabled=true>"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="select-fruit">"Favorite Fruit"</FieldLabel>
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")]>
                <SelectTrigger id="select-fruit">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <FieldDescription>"Choose your favorite fruit from the list."</FieldDescription>
        </Field>
    }
}

#[component]
pub fn CSelect9() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <FieldLabel html_for="select-fruit-invalid">"Favorite Fruit"</FieldLabel>
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry")]>
                <SelectTrigger id="select-fruit-invalid" attr:aria-invalid="true">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <FieldError errors=vec!["Please select a valid fruit.".to_string()] />
        </Field>
    }
}

#[component]
pub fn CSelect10() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-disabled="true">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")] disabled=true>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes" disabled=true>"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect11() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default)>
                    "Open Dialog"
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Select Example"</DialogTitle>
                        <DialogDescription>"Use the select below to choose a fruit."</DialogDescription>
                    </DialogHeader>
                    <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")]>
                        <SelectTrigger class="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent align_item_with_trigger=false>
                            <SelectGroup>
                                <SelectItem>"Select a fruit"</SelectItem>
                                <SelectItem value="apple">"Apple"</SelectItem>
                                <SelectItem value="banana">"Banana"</SelectItem>
                                <SelectItem value="blueberry">"Blueberry"</SelectItem>
                                <SelectItem value="grapes">"Grapes"</SelectItem>
                                <SelectItem value="pineapple">"Pineapple"</SelectItem>
                            </SelectGroup>
                        </SelectContent>
                    </Select>
                </DialogContent>
            </Dialog>
        </Field>
    }
}

#[component]
pub fn CSelect12() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple"), ("strawberry", "Strawberry"), ("watermelon", "Watermelon")] multiple=true default_values=Values::default()>
                <SelectTrigger class="w-full">
                    <SelectValue view=|chosen: Values| if chosen.is_empty() { Some("Select fruits".to_string()) } else if chosen.len() == 1 { if chosen.first() == "apple" { Some("Apple".to_string()) } else if chosen.first() == "banana" { Some("Banana".to_string()) } else if chosen.first() == "blueberry" { Some("Blueberry".to_string()) } else if chosen.first() == "grapes" { Some("Grapes".to_string()) } else if chosen.first() == "pineapple" { Some("Pineapple".to_string()) } else if chosen.first() == "strawberry" { Some("Strawberry".to_string()) } else if chosen.first() == "watermelon" { Some("Watermelon".to_string()) } else { None } } else { Some(format!("{} fruits selected", chosen.len())) } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                        <SelectItem value="strawberry">"Strawberry"</SelectItem>
                        <SelectItem value="watermelon">"Watermelon"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect13() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center gap-2">
            <Input attr:placeholder="Search..." class="flex-1" />
            <Select items=[("", "Filter"), ("all", "All"), ("active", "Active"), ("inactive", "Inactive")]>
                <SelectTrigger class="w-[140px]">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Filter"</SelectItem>
                        <SelectItem value="all">"All"</SelectItem>
                        <SelectItem value="active">"Active"</SelectItem>
                        <SelectItem value="inactive">"Inactive"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </div>
    }
}

#[component]
pub fn CSelect14() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center gap-2">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry")]>
                <SelectTrigger class="grow">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Button>"Submit"</Button>
        </div>
    }
}

#[component]
pub fn CSelect15() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=true>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect16() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="read_write" items=[("full_access", "Full access"), ("read_write", "Read and write"), ("read_only", "Read only"), ("no_access", "No access")]>
                <SelectTrigger class="w-[240px] [&_small]:hidden">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "full_access" => "Full access",
                            "read_write" => "Read and write",
                            "read_only" => "Read only",
                            "no_access" => "No access",
                            _ => "",
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="full_access" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Full access"</span>
                                <small class="text-muted-foreground text-xs">"Can modify list access"</small>
                            </span>
                        </SelectItem>
                        <SelectItem value="read_write" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Read and write"</span>
                                <small class="text-muted-foreground text-xs">
                                    "Can edit & publish lists"
                                </small>
                            </span>
                        </SelectItem>
                        <SelectItem value="read_only" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Read only"</span>
                                <small class="text-muted-foreground text-xs">"Can only view lists"</small>
                            </span>
                        </SelectItem>
                        <SelectItem value="no_access" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"No access"</span>
                                <small class="text-muted-foreground text-xs">
                                    "Cannot view or edit lists"
                                </small>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect17() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="2" items=[("1", "In Progress"), ("2", "Completed"), ("3", "Pending"), ("4", "Cancelled"), ("5", "Rejected")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-violet-500") />
                                    <span>"In Progress"</span>
                                </span>
                            }.into_any(),
                            "2" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-green-500") />
                                    <span>"Completed"</span>
                                </span>
                            }.into_any(),
                            "3" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-primary") />
                                    <span>"Pending"</span>
                                </span>
                            }.into_any(),
                            "4" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-yellow-500") />
                                    <span>"Cancelled"</span>
                                </span>
                            }.into_any(),
                            "5" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-destructive") />
                                    <span>"Rejected"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-violet-500") />
                                <span>"In Progress"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="2">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-green-500") />
                                <span>"Completed"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="3">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-primary") />
                                <span>"Pending"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="4">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-yellow-500") />
                                <span>"Cancelled"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="5">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-destructive") />
                                <span>"Rejected"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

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

#[component]
pub fn CSelect19() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="3" items=[("1", "In Progress"), ("2", "Completed"), ("3", "Pending"), ("4", "Cancelled"), ("5", "Rejected")]>
                <SelectTrigger class="w-[200px]">
                    <span class="flex items-center gap-2">
                        "Status:"
                        <SelectValue view=|chosen: Values| match chosen.first() {
                                "1" => view! {
                                    <Badge variant=BadgeVariant::WarningOutline>"In Progress"</Badge>
                                }.into_any(),
                                "2" => view! {
                                    <Badge variant=BadgeVariant::SuccessOutline>"Completed"</Badge>
                                }.into_any(),
                                "3" => view! {
                                    <Badge variant=BadgeVariant::InfoOutline>"Pending"</Badge>
                                }.into_any(),
                                "4" => view! {
                                    <Badge variant=BadgeVariant::PrimaryOutline>"Cancelled"</Badge>
                                }.into_any(),
                                "5" => view! {
                                    <Badge variant=BadgeVariant::DestructiveOutline>"Rejected"</Badge>
                                }.into_any(),
                                _ => "".into_any(),
                            } />
                    </span>
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectItem value="1">
                        <Badge variant=BadgeVariant::WarningOutline>"In Progress"</Badge>
                    </SelectItem>
                    <SelectItem value="2">
                        <Badge variant=BadgeVariant::SuccessOutline>"Completed"</Badge>
                    </SelectItem>
                    <SelectItem value="3">
                        <Badge variant=BadgeVariant::InfoOutline>"Pending"</Badge>
                    </SelectItem>
                    <SelectItem value="4">
                        <Badge variant=BadgeVariant::PrimaryOutline>"Cancelled"</Badge>
                    </SelectItem>
                    <SelectItem value="5">
                        <Badge variant=BadgeVariant::DestructiveOutline>"Rejected"</Badge>
                    </SelectItem>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect20() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select an option"), ("1", "Option 1"), ("2", "Option 2"), ("3", "Option 3")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1" class="pr-2! pl-8 [&>span:last-child]:right-auto [&>span:last-child]:left-2">
                            "Option 1"
                        </SelectItem>
                        <SelectItem value="2" class="pr-2! pl-8 [&>span:last-child]:right-auto [&>span:last-child]:left-2">
                            "Option 2"
                        </SelectItem>
                        <SelectItem value="3" class="pr-2! pl-8 [&>span:last-child]:right-auto [&>span:last-child]:left-2">
                            "Option 3"
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect21() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    view! {
        <Field class="max-w-xs">
            <Select value=Signal::derive(move || value.get().unwrap_or_default()) on_value_change=move |next: String| value.set(Some(next).filter(|v| !v.is_empty())) items=[("", "Select framework"), ("next", "Next.js"), ("svelte", "SvelteKit"), ("nuxt", "Nuxt.js"), ("remix", "Remix"), ("astro", "Astro")]>
                <SelectTrigger class=Signal::derive(move || cn!(if value.get().is_some() { "[&>svg:last-child]:hidden!" } else { "" }))>
                    <SelectValue />
                    {move || (value.get().is_some()).then(|| view! {
                            <div role="button" on:click=move |ev| {
                                    ev.stop_propagation();
                                    value.set(None);
                                } class="text-muted-foreground hover:text-foreground flex size-4 items-center justify-center rounded-sm opacity-70 transition-opacity hover:opacity-100 focus:outline-none">
                                <Icon icon=lucide::XICON class="size-4" />
                                <span class="sr-only">"Clear selection"</span>
                            </div>
                    })}
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectItem value="next">"Next.js"</SelectItem>
                    <SelectItem value="svelte">"SvelteKit"</SelectItem>
                    <SelectItem value="nuxt">"Nuxt.js"</SelectItem>
                    <SelectItem value="remix">"Remix"</SelectItem>
                    <SelectItem value="astro">"Astro"</SelectItem>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect22() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    view! {
        <Field class="max-w-xs">
            <Select value=Signal::derive(move || value.get().unwrap_or_default()) on_value_change=move |next: String| value.set(Some(next).filter(|v| !v.is_empty())) items=[("", "Select an option"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple"), ("strawberry", "Strawberry")]>
                <SelectTrigger class="w-[200px] [&>svg:last-child]:hidden!">
                    <SelectValue />
                    {move || if value.get().is_some() { view! {
                                <div role="button" on:click=move |ev| {
                                        ev.stop_propagation();
                                        value.set(None);
                                    } class="text-muted-foreground hover:text-foreground flex size-4 items-center justify-center rounded-sm opacity-70 transition-opacity hover:opacity-100 focus:outline-none">
                                    <Icon icon=lucide::XICON class="size-4" />
                                    <span class="sr-only">"Clear selection"</span>
                                </div>
                        }.into_any() } else { view! {
                                <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="text-muted-foreground size-4" />
                    }.into_any() }}
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                        <SelectItem value="strawberry">"Strawberry"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect24() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a framework"), ("react", "React"), ("vue", "Vue"), ("angular", "Angular"), ("nodejs", "Node.js"), ("python", "Python"), ("go", "Go")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectLabel>"Frontend"</SelectLabel>
                        <SelectItem value="react">"React"</SelectItem>
                        <SelectItem value="vue">"Vue"</SelectItem>
                        <SelectItem value="angular">"Angular"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Backend"</SelectLabel>
                        <SelectItem value="nodejs">"Node.js"</SelectItem>
                        <SelectItem value="python">"Python"</SelectItem>
                        <SelectItem value="go">"Go"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect25() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="us" items=[("us", "United States"), ("gb", "United Kingdom"), ("de", "Germany"), ("fr", "France"), ("jp", "Japan"), ("au", "Australia")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "us" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇺🇸"</span>
                                    <span>"United States"</span>
                                </span>
                            }.into_any(),
                            "gb" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇬🇧"</span>
                                    <span>"United Kingdom"</span>
                                </span>
                            }.into_any(),
                            "de" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇩🇪"</span>
                                    <span>"Germany"</span>
                                </span>
                            }.into_any(),
                            "fr" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇫🇷"</span>
                                    <span>"France"</span>
                                </span>
                            }.into_any(),
                            "jp" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇯🇵"</span>
                                    <span>"Japan"</span>
                                </span>
                            }.into_any(),
                            "au" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"🇦🇺"</span>
                                    <span>"Australia"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="us">
                            <span class="flex items-center gap-2">
                                <span>"🇺🇸"</span>
                                <span>"United States"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="gb">
                            <span class="flex items-center gap-2">
                                <span>"🇬🇧"</span>
                                <span>"United Kingdom"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="de">
                            <span class="flex items-center gap-2">
                                <span>"🇩🇪"</span>
                                <span>"Germany"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="fr">
                            <span class="flex items-center gap-2">
                                <span>"🇫🇷"</span>
                                <span>"France"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="jp">
                            <span class="flex items-center gap-2">
                                <span>"🇯🇵"</span>
                                <span>"Japan"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="au">
                            <span class="flex items-center gap-2">
                                <span>"🇦🇺"</span>
                                <span>"Australia"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect26() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="all" items=[("all", "All Status"), ("active", "Active"), ("inactive", "Inactive"), ("pending", "Pending"), ("archived", "Archived")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "all" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"All Status"</span>
                                </span>
                            }.into_any(),
                            "active" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-green-500" />
                                    <span>"Active"</span>
                                </span>
                            }.into_any(),
                            "inactive" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-red-500" />
                                    <span>"Inactive"</span>
                                </span>
                            }.into_any(),
                            "pending" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-yellow-500" />
                                    <span>"Pending"</span>
                                </span>
                            }.into_any(),
                            "archived" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-gray-400" />
                                    <span>"Archived"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="all">
                            <span class="flex items-center gap-2">
                                <span>"All Status"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="active">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-green-500" />
                                <span>"Active"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="inactive">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-red-500" />
                                <span>"Inactive"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="pending">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-yellow-500" />
                                <span>"Pending"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="archived">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-gray-400" />
                                <span>"Archived"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect27() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="startup" items=[("startup", "Startup"), ("business", "Business"), ("enterprise", "Enterprise")]>
                <SelectTrigger class="w-[240px] [&_span.text-muted-foreground]:hidden">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "startup" => "Startup",
                            "business" => "Business",
                            "enterprise" => "Enterprise",
                            _ => "",
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="startup" class="[&_svg]:text-primary">
                            <div class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Startup"</span>
                                <span class="text-muted-foreground text-xs">"For small teams up to 10"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="business" class="[&_svg]:text-primary">
                            <div class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Business"</span>
                                <span class="text-muted-foreground text-xs">"For growing companies"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="enterprise" class="[&_svg]:text-primary">
                            <div class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Enterprise"</span>
                                <span class="text-muted-foreground text-xs">"Unlimited everything"</span>
                            </div>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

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

#[component]
pub fn CSelect30() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="none" items=[("none", "No Priority"), ("urgent", "Urgent"), ("high", "High"), ("medium", "Medium"), ("low", "Low")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "none" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>
                                        "No Priority"
                                    </Badge>
                                </span>
                            }.into_any(),
                            "urgent" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm>
                                        "Urgent"
                                    </Badge>
                                </span>
                            }.into_any(),
                            "high" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"High"</Badge>
                                </span>
                            }.into_any(),
                            "medium" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                        "Medium"
                                    </Badge>
                                </span>
                            }.into_any(),
                            "low" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Low"</Badge>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="none">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"No Priority"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="urgent">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm>"Urgent"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="high">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"High"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="medium">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Medium"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="low">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Low"</Badge>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect31() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="sans" items=[("sans", "Inter"), ("mono", "Mono"), ("serif", "Serif")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "sans" => view! {
                                <span class="font-sans">"Inter"</span>
                            }.into_any(),
                            "mono" => view! {
                                <span class="font-mono">"Mono"</span>
                            }.into_any(),
                            "serif" => view! {
                                <span class="font-serif">"Serif"</span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="sans">
                            <span class="font-sans">"Inter"</span>
                        </SelectItem>
                        <SelectItem value="mono">
                            <span class="font-mono">"Mono"</span>
                        </SelectItem>
                        <SelectItem value="serif">
                            <span class="font-serif">"Serif"</span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect32() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="documents" items=[("documents", "Documents"), ("images", "Images"), ("archives", "Archives")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "documents" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::FILE_TEXT_ICON class="size-4" />
                                    <span>"Documents"</span>
                                </span>
                            }.into_any(),
                            "images" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::IMAGE_ICON class="size-4" />
                                    <span>"Images"</span>
                                </span>
                            }.into_any(),
                            "archives" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::ARCHIVE_ICON class="size-4" />
                                    <span>"Archives"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="documents">
                            <span class="flex items-center gap-2">
                                <Icon icon=lucide::FILE_TEXT_ICON class="size-4" />
                                <span>"Documents"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="images">
                            <span class="flex items-center gap-2">
                                <Icon icon=lucide::IMAGE_ICON class="size-4" />
                                <span>"Images"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="archives">
                            <span class="flex items-center gap-2">
                                <Icon icon=lucide::ARCHIVE_ICON class="size-4" />
                                <span>"Archives"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CSelect33() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a size"), ("sm", "Small"), ("md", "Medium"), ("lg", "Large"), ("xl", "Extra Large")]>
                <SelectTrigger size=SelectSize::Sm>
                    <SelectValue placeholder="Select a size" />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a size"</SelectItem>
                        <SelectItem value="sm">"Small"</SelectItem>
                        <SelectItem value="md">"Medium"</SelectItem>
                        <SelectItem value="lg">"Large"</SelectItem>
                        <SelectItem value="xl">"Extra Large"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
