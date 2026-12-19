use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

struct Member {
    id: &'static str,
    label: &'static str,
    avatar: Option<&'static str>,
    initials: &'static str,
    is_current_user: bool,
}

/// Choosing it clears the selection.
const NOBODY: &str = "none";

static MEMBERS: [Member; 12] = [
    Member {
        id: "alex-morgan",
        label: "Alex Morgan",
        avatar: Some("https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80"),
        initials: "AM",
        is_current_user: true,
    },
    Member {
        id: "emma-carter",
        label: "Emma Carter",
        avatar: Some("https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80"),
        initials: "EC",
        is_current_user: false,
    },
    Member { id: "ryan-mitchell", label: "Ryan Mitchell", avatar: None, initials: "RM", is_current_user: false },
    Member {
        id: "olivia-bennett",
        label: "Olivia Bennett",
        avatar: Some("https://images.unsplash.com/photo-1517841905240-472988babdf9?w=96&h=96&dpr=2&q=80"),
        initials: "OB",
        is_current_user: false,
    },
    Member {
        id: "ethan-brooks",
        label: "Ethan Brooks",
        avatar: Some("https://images.unsplash.com/photo-1504593811423-6dd665756598?w=96&h=96&dpr=2&q=80"),
        initials: "EB",
        is_current_user: false,
    },
    Member {
        id: "sophia-reed",
        label: "Sophia Reed",
        avatar: Some("https://images.unsplash.com/photo-1488426862026-3ee34a7d66df?w=96&h=96&dpr=2&q=80"),
        initials: "SR",
        is_current_user: false,
    },
    Member {
        id: "lucas-hayes",
        label: "Lucas Hayes",
        avatar: Some("https://images.unsplash.com/photo-1504257432389-52343af06ae3?w=96&h=96&dpr=2&q=80"),
        initials: "LH",
        is_current_user: false,
    },
    Member { id: "ava-sinclair", label: "Ava Sinclair", avatar: None, initials: "AS", is_current_user: false },
    Member {
        id: "mia-parker",
        label: "Mia Parker",
        avatar: Some("https://images.unsplash.com/photo-1531123897727-8f129e1688ce?w=96&h=96&dpr=2&q=80"),
        initials: "MP",
        is_current_user: false,
    },
    Member {
        id: "noah-foster",
        label: "Noah Foster",
        avatar: Some("https://images.unsplash.com/photo-1506795660185-2f0c6a1c7f6c?w=96&h=96&dpr=2&q=80"),
        initials: "NF",
        is_current_user: false,
    },
    Member { id: "grace-collins", label: "Grace Collins", avatar: None, initials: "GC", is_current_user: false },
    Member {
        id: "jack-turner",
        label: "Jack Turner",
        avatar: Some("https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80"),
        initials: "JT",
        is_current_user: false,
    },
];

#[component]
pub fn CCombobox24() -> impl IntoView {
    let members = RwSignal::new(MEMBERS[..5].iter().map(|member| member.id.to_string()).collect::<Vec<_>>());
    let choose = move |next: Vec<String>| {
        members.set(if next.iter().any(|id| id == NOBODY) { Vec::new() } else { next });
    };
    let items: Vec<_> =
        [(NOBODY, "No members")].into_iter().chain(MEMBERS.iter().map(|member| (member.id, member.label))).collect();
    let option = |member: &'static Member| {
        view! { <ComboboxItem value=member.id>{member_row(member)}</ComboboxItem> }
    };
    view! {
        <Field class="max-w-xs">
            <Combobox
                multiple=true
                items=items
                values=members
                on_values_change=choose
                auto_highlight=true
            >
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=summary />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Select members" class="mb-1" />
                    <ComboboxEmpty>"No members found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value=NOBODY>{no_members("No members")}</ComboboxItem>
                        <ComboboxSeparator />
                        {MEMBERS.iter().map(option).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

fn summary(selected: Values) -> AnyView {
    const VISIBLE: usize = 4;
    let selected: Vec<_> = selected.0.iter().filter_map(|id| MEMBERS.iter().find(|member| member.id == id)).collect();
    if selected.is_empty() {
        return no_members("Members").into_any();
    }
    let names: Vec<_> = selected.iter().map(|member| member.label).collect();
    let count = match selected.len() {
        1 => "1 member".to_string(),
        5 => "+1 member".to_string(),
        total if total > VISIBLE => format!("+{} members", total - VISIBLE),
        total => format!("{total} members"),
    };
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <span class="sr-only">"Selected members: " {names.join(", ")}</span>
            <AvatarGroup class="-space-x-1">
                {selected.into_iter().take(VISIBLE).map(avatar).collect_view()}
            </AvatarGroup>
            <span class="truncate">{count}</span>
        </span>
    }
    .into_any()
}

fn no_members(label: &'static str) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Icon icon=lucide::USERS_ICON class="size-4 shrink-0 text-muted-foreground" />
            <span class="truncate">{label}</span>
        </span>
    }
}

fn avatar(member: &'static Member) -> impl IntoView {
    view! {
        <Avatar class="size-5">
            {member.avatar.map(|src| view! { <AvatarImage src=src alt=member.label /> })}
            <AvatarFallback class="text-foreground text-[9px]">{member.initials}</AvatarFallback>
        </Avatar>
    }
}

fn member_row(member: &'static Member) -> impl IntoView {
    view! {
        <Item size=ItemSize::Xs class="p-0">
            <ItemMedia>{avatar(member)}</ItemMedia>
            <ItemContent>
                <ItemTitle class="gap-1 whitespace-nowrap">
                    <span>{member.label}</span>
                    {member.is_current_user.then(|| view! { <span class="text-muted-foreground font-normal">"(You)"</span> })}
                </ItemTitle>
            </ItemContent>
        </Item>
    }
}
