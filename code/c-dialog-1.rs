use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

#[derive(Clone)]
struct Profile {
    name: String,
    username: String,
}

#[component]
pub fn CDialog1() -> impl IntoView {
    let open = RwSignal::new(false);
    let profile = RwSignal::new(Profile { name: "Pedro Duarte".into(), username: "@peduarte".into() });
    let save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let form = event_target(&ev);
        let Ok(data) = FormData::new_with_form(&form) else { return };
        let field = |name: &str| data.get(name).as_string().unwrap_or_default();
        profile.set(Profile { name: field("name"), username: field("username") });
        open.set(false);
    };
    view! {
        <div class="flex items-center justify-center">
            <Dialog open=open on_open_change=move |next| open.set(next)>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Basic Dialog"</DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Edit profile"</DialogTitle>
                        <DialogDescription>
                            "Make changes to your profile here. Click save when you're done. Your profile will be updated immediately."
                        </DialogDescription>
                    </DialogHeader>
                    // The form sits inside the portaled content so Save can submit it.
                    <form on:submit=save class="contents">
                        <FieldGroup>
                            <Field>
                                <FieldLabel html_for="reui-dialog-1-name">"Name"</FieldLabel>
                                <Input
                                    attr:id="reui-dialog-1-name"
                                    attr:name="name"
                                    attr:value=profile.get_untracked().name
                                />
                            </Field>
                            <Field>
                                <FieldLabel html_for="reui-dialog-1-username">"Username"</FieldLabel>
                                <Input
                                    attr:id="reui-dialog-1-username"
                                    attr:name="username"
                                    attr:value=profile.get_untracked().username
                                />
                            </Field>
                        </FieldGroup>
                        <DialogFooter>
                            <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Cancel"</DialogClose>
                            <Button r#type="submit">"Save changes"</Button>
                        </DialogFooter>
                    </form>
                </DialogContent>
            </Dialog>
        </div>
    }
}
