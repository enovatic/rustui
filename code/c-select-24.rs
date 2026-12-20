use leptos::prelude::*;
use rustui::*;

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
