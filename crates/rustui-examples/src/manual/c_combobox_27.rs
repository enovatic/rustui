use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

const NO_TEAM: &str = "no-team";

const TEAMS: [(&str, &str, IconData, &str); 5] = [
    ("testo-growth", "Testo Growth", lucide::SPARKLES_ICON, "text-lime-600! [&_*]:text-lime-600!"),
    ("atlas-platform", "Atlas Platform", lucide::LAYERS_ICON, "text-sky-600! [&_*]:text-sky-600!"),
    ("nova-studio", "Nova Studio", lucide::BRIEFCASE_BUSINESS_ICON, "text-violet-600! [&_*]:text-violet-600!"),
    ("pulse-support", "Pulse Support", lucide::PACKAGE_ICON, "text-rose-600! [&_*]:text-rose-600!"),
    ("orbit-ops", "Orbit Ops", lucide::GIT_BRANCH_ICON, "text-amber-600! [&_*]:text-amber-600!"),
];

#[component]
pub fn CCombobox27() -> impl IntoView {
    let team = RwSignal::new(TEAMS[0].0.to_string());
    let choose = move |next: String| team.set(if next.is_empty() { NO_TEAM.into() } else { next });
    let items: Vec<_> = [(NO_TEAM, "No team")].into_iter().chain(TEAMS.map(|(id, label, ..)| (id, label))).collect();
    let option = |id: &'static str| view! { <ComboboxItem value=id>{team_row(id)}</ComboboxItem> };
    view! {
        <Field class="max-w-xs">
            <Combobox items=items value=team on_value_change=choose auto_highlight=true>
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| team_row(chosen.first()) />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Select team" class="mb-1" />
                    <ComboboxEmpty>"No teams found."</ComboboxEmpty>
                    <ComboboxList>
                        {option(NO_TEAM)}
                        <ComboboxSeparator />
                        {TEAMS.map(|(id, ..)| option(id)).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

fn team_row(id: &str) -> impl IntoView + use<> {
    let team = TEAMS.iter().find(|(other, ..)| *other == id);
    let (label, icon, color) = team
        .map_or(("No team", lucide::USERS_ICON, "text-muted-foreground"), |(_, label, icon, color)| {
            (*label, *icon, *color)
        });
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Icon icon=icon class=cn!("size-4 shrink-0", color) />
            <span class="truncate">{label}</span>
        </span>
    }
}
