use leptos::prelude::*;
use rustui::*;
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Role {
    Director,
    Lead,
    Principal,
    Staff,
    Senior,
    Mid,
}

struct Member {
    avatar: String,
    role: Role,
    status: Option<&'static str>,
}

// Une seule échelle : la couleur du rôle porte un rang, pas une équipe.
fn role_badge(role: Role) -> impl IntoView {
    let (variant, pin, name) = match role {
        Role::Director => (BadgeVariant::PrimaryOutline, "text-primary!", "Director"),
        Role::Lead => (BadgeVariant::PrimaryOutline, "text-primary!", "Lead"),
        Role::Principal => (BadgeVariant::InfoOutline, "text-info-foreground!", "Principal"),
        Role::Staff => (BadgeVariant::InfoOutline, "text-info-foreground!", "Staff"),
        Role::Senior => (BadgeVariant::SuccessOutline, "text-success-foreground!", "Senior"),
        Role::Mid => (BadgeVariant::WarningOutline, "text-warning-foreground!", "Mid"),
    };
    view! { <Badge variant=variant class=cn!("shrink-0", pin)>{name}</Badge> }
}

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|part| part.chars().next()).collect()
}

fn member_avatar(member: &CascaderNode, class: &'static str, fallback_class: &'static str) -> impl IntoView {
    let src = member.data_as::<Member>().map(|data| data.avatar.clone()).unwrap_or_default();
    let (label, short) = (member.label.clone(), initials(&member.label));
    view! {
        <Avatar class=class>
            <AvatarImage src=src alt=label />
            <AvatarFallback class=fallback_class>{short.clone()}</AvatarFallback>
        </Avatar>
    }
}

fn member(value: &str, label: &str, photo: &str, role: Role, status: Option<&'static str>) -> CascaderNode {
    let avatar = format!("https://images.unsplash.com/photo-{photo}?w=96&h=96&dpr=2&q=80");
    CascaderNode::new(value, label).data(Member { avatar, role, status })
}

fn team<const N: usize>(value: &str, label: &str, members: [CascaderNode; N]) -> CascaderNode {
    CascaderNode::new(value, label).children(members)
}

fn teams() -> Vec<CascaderNode> {
    vec![
        team(
            "engineering",
            "Engineering",
            [
                member("eng.ada", "Ada Whitfield", "1535713875002-d1d0cf377fde", Role::Staff, Some("online")),
                member("eng.marcus", "Marcus Bell", "1519699047748-de8e457a634e", Role::Senior, Some("away")),
                member("eng.priya", "Priya Raman", "1584308972272-9e4e7685e80f", Role::Lead, Some("online")),
            ],
        ),
        team(
            "design",
            "Design",
            [
                member("design.june", "June Okafor", "1485893086445-ed75865251e0", Role::Principal, Some("online")),
                member("design.theo", "Theo Lindqvist", "1607990281513-2c110a25bd8c", Role::Mid, Some("away")),
            ],
        ),
        team(
            "product",
            "Product",
            [
                member("product.samira", "Samira Haddad", "1527980965255-d3b416303d12", Role::Director, Some("online")),
                member("product.owen", "Owen Fitzgerald", "1543299750-19d1d6297053", Role::Senior, Some("away")),
            ],
        ),
        team(
            "marketing",
            "Marketing",
            [
                member("marketing.lena", "Lena Vasquez", "1620075225255-8c2051b6c015", Role::Lead, Some("online")),
                member("marketing.dmitri", "Dmitri Sokolov", "1485206412256-701ccc5b93ca", Role::Mid, Some("away")),
            ],
        ),
        team(
            "sales",
            "Sales",
            [
                member("sales.nadia", "Nadia Petrova", "1542595913-85d69b0edbaf", Role::Lead, Some("online")),
                member("sales.tom", "Tom Ashworth", "1535713875002-d1d0cf377fde", Role::Mid, Some("away")),
            ],
        ),
        team(
            "support",
            "Support",
            [
                member("support.hana", "Hana Yoshida", "1519699047748-de8e457a634e", Role::Senior, Some("online")),
                member("support.felix", "Felix Nkemelu", "1607990281513-2c110a25bd8c", Role::Mid, Some("away")),
            ],
        ),
        team(
            "data",
            "Data",
            [
                member("data.ines", "Ines Moreau", "1485893086445-ed75865251e0", Role::Senior, Some("online")),
                member("data.raj", "Raj Bhatia", "1584308972272-9e4e7685e80f", Role::Staff, Some("away")),
            ],
        ),
    ]
}

#[component]
pub fn CCascader5() -> impl IntoView {
    let value = RwSignal::new(String::new());
    // Seul le libellé change : le compte, le chevron et la coche restent ceux de la ligne.
    let render_label: CascaderItemView = Arc::new(|node, state| {
        if state.branch {
            return Some(
                view! { <span class="w-full truncate text-start font-medium">{node.label.clone()}</span> }.into_any(),
            );
        }
        let data = node.data_as::<Member>();
        let dot =
            if data.and_then(|data| data.status) == Some("online") { "bg-success" } else { "bg-muted-foreground/40" };
        let role = data.map(|data| data.role);
        Some(
            view! {
                <span class="flex w-full min-w-0 items-center gap-2">
                    <span class="relative shrink-0">
                        {member_avatar(node, "size-6", "text-[10px]")}
                        <span
                            aria-hidden="true"
                            class=format!("ring-popover absolute -end-0.5 -bottom-0.5 size-2 rounded-full ring-2 {dot}")
                        ></span>
                    </span>
                    // Le nom ne grandit pas : le badge reste collé à lui et la place libre passe après les deux.
                    <span class="min-w-0 truncate text-start">{node.label.clone()}</span>
                    {role.map(role_badge)}
                </span>
            }
            .into_any(),
        )
    });
    let selected_view: CascaderValueView = Arc::new(|selected, _path| {
        let Some(node) = selected.into_iter().next() else {
            return view! { <span class="text-muted-foreground truncate">"Assign to someone"</span> }.into_any();
        };
        let avatar = node.data_as::<Member>().is_some().then(|| member_avatar(&node, "size-5", "text-[9px]"));
        view! {
            {avatar}
            <span class="truncate">{node.label.clone()}</span>
        }
        .into_any()
    });
    view! {
        <div class="flex w-full justify-center p-4">
            <Cascader items=teams() value=value on_value_change=move |next| value.set(next) render_label=render_label>
                <CascaderTrigger
                    attr:aria-label="Assignee"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue class="gap-2" view=selected_view />
                </CascaderTrigger>
                <CascaderContent class="w-80">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput />
                        </CascaderNav>
                        <CascaderBreadcrumb />
                        <CascaderEmpty />
                        <CascaderList>
                            <CascaderItems />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
        </div>
    }
}
