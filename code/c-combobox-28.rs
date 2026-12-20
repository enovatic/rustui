use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

struct Member {
    id: &'static str,
    label: &'static str,
    avatar: &'static str,
    initials: &'static str,
    is_current_user: bool,
}

const NOBODY: &str = "none";
const INVITE: &str = "invite";

static MEMBERS: [Member; 5] = [
    Member {
        id: "alex-morgan",
        label: "Alex Morgan",
        avatar: "https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80",
        initials: "AM",
        is_current_user: true,
    },
    Member {
        id: "emma-carter",
        label: "Emma Carter",
        avatar: "https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80",
        initials: "EC",
        is_current_user: false,
    },
    Member {
        id: "ryan-mitchell",
        label: "Ryan Mitchell",
        avatar: "https://images.unsplash.com/photo-1506794778202-cad84cf45f1d?w=96&h=96&dpr=2&q=80",
        initials: "RM",
        is_current_user: false,
    },
    Member {
        id: "olivia-bennett",
        label: "Olivia Bennett",
        avatar: "https://images.unsplash.com/photo-1517841905240-472988babdf9?w=96&h=96&dpr=2&q=80",
        initials: "OB",
        is_current_user: false,
    },
    Member {
        id: "ethan-brooks",
        label: "Ethan Brooks",
        avatar: "https://images.unsplash.com/photo-1504593811423-6dd665756598?w=96&h=96&dpr=2&q=80",
        initials: "EB",
        is_current_user: false,
    },
];

#[component]
pub fn CCombobox28() -> impl IntoView {
    let assignee = RwSignal::new(NOBODY.to_string());
    let choose = move |next: String| {
        // Inviting someone is an action, not a choice.
        if !next.is_empty() && next != INVITE {
            assignee.set(next);
        }
    };
    let members = MEMBERS.iter().map(|member| (member.id, member.label));
    let items: Vec<_> = [(NOBODY, "No assignee")].into_iter().chain(members).chain([(INVITE, "Invite...")]).collect();
    let option = |member: &'static Member| {
        view! { <ComboboxItem value=member.id>{member_row(member)}</ComboboxItem> }
    };
    view! {
        <Field class="max-w-xs">
            <Combobox items=items value=assignee on_value_change=choose auto_highlight=true>
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=chosen />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Select assignee" class="mb-1" />
                    <ComboboxEmpty>"No assignees found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value=NOBODY>{entry(lucide::USER_ICON, "No assignee")}</ComboboxItem>
                        <ComboboxSeparator />
                        <ComboboxGroup items=MEMBERS.each_ref().map(|member| member.id)>
                            <ComboboxLabel>"Team members"</ComboboxLabel>
                            <ComboboxCollection>{MEMBERS.iter().map(option).collect_view()}</ComboboxCollection>
                        </ComboboxGroup>
                        <ComboboxSeparator />
                        <ComboboxGroup items=[INVITE]>
                            <ComboboxLabel>"New user"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value=INVITE>{entry(lucide::SEND_ICON, "Invite...")}</ComboboxItem>
                            </ComboboxCollection>
                        </ComboboxGroup>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

fn chosen(assignee: Values) -> AnyView {
    let Some(member) = MEMBERS.iter().find(|member| member.id == assignee.first()) else {
        return entry(lucide::USER_ICON, "No assignee").into_any();
    };
    view! {
        <span class="flex min-w-0 items-center gap-2">
            {avatar(member)}
            <span class="truncate">{member.label}</span>
        </span>
    }
    .into_any()
}

fn entry(icon: IconData, label: &'static str) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Icon icon=icon class="size-4 shrink-0 text-muted-foreground" />
            <span class="truncate">{label}</span>
        </span>
    }
}

fn avatar(member: &'static Member) -> impl IntoView {
    view! {
        <Avatar class="size-5">
            <AvatarImage src=member.avatar alt=member.label />
            <AvatarFallback class="text-[9px]">{member.initials}</AvatarFallback>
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
