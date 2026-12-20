use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar21() -> impl IntoView {
    view! {
        <Frame>
            <FramePanel class="flex items-center gap-2 p-2!">
                <AvatarGroup>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/maxleiter.png" alt="@maxleiter" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/evilrabbit.png" alt="@evilrabbit" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/leerob.png" alt="@leerob" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                </AvatarGroup>
                <p class="text-muted-foreground me-1.5 text-xs">
                    "Joined by "
                    <span class="text-foreground font-semibold">"500+"</span>
                    " "
                    {"developers."}
                </p>
            </FramePanel>
        </Frame>
    }
}
