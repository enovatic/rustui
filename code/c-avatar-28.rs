use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAvatar28() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-center">
            <AvatarGroup>
                <Avatar>
                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="sarah@example.com" class="grayscale" />
                    <AvatarFallback>"CN"</AvatarFallback>
                </Avatar>
                <Avatar>
                    <AvatarImage src="https://github.com/maxleiter.png" alt="@maxleiter" class="grayscale" />
                    <AvatarFallback>"LR"</AvatarFallback>
                </Avatar>
                <Avatar>
                    <AvatarImage src="https://github.com/evilrabbit.png" alt="@evilrabbit" class="grayscale" />
                    <AvatarFallback>"ER"</AvatarFallback>
                </Avatar>
                <AvatarGroupCount attr:aria-label="Add collaborator">
                    <Icon icon=lucide::USER_PLUS_ICON decorative=false attr:aria-hidden="true" />
                </AvatarGroupCount>
            </AvatarGroup>
            <div class="space-y-0.5">
                <h3 class="text-sm font-medium">"No active collaborators"</h3>
                <p class="text-muted-foreground text-xs">"Invite teammates to start working together."</p>
            </div>
        </div>
    }
}
