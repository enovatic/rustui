use leptos::prelude::*;
use rustui::*;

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
