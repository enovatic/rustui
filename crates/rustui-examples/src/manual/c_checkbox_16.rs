use leptos::prelude::*;
use rustui::*;
use std::collections::HashSet;

struct Permission {
    id: &'static str,
    label: &'static str,
    children: &'static [Permission],
}

const fn group(id: &'static str, label: &'static str, children: &'static [Permission]) -> Permission {
    Permission { id, label, children }
}

const fn leaf(id: &'static str, label: &'static str) -> Permission {
    group(id, label, &[])
}

static PERMISSIONS: Permission = group(
    "admin",
    "Administration",
    &[
        group(
            "user-management",
            "User Management",
            &[leaf("view-users", "View Users"), leaf("create-users", "Create Users"), leaf("edit-users", "Edit Users")],
        ),
        group(
            "role-management",
            "Role Management",
            &[leaf("view-roles", "View Roles"), leaf("assign-roles", "Assign Roles")],
        ),
    ],
);

impl Permission {
    /// Permissions élémentaires contenues dans celle-ci.
    fn leaves(&'static self) -> Vec<&'static str> {
        if self.children.is_empty() {
            return vec![self.id];
        }
        self.children.iter().flat_map(Self::leaves).collect()
    }
}

#[component]
fn PermissionRow(
    item: &'static Permission,
    granted: RwSignal<HashSet<&'static str>>,
    #[prop(optional)] level: usize,
) -> AnyView {
    let count = move || granted.with(|granted| item.leaves().iter().filter(|id| granted.contains(*id)).count());
    let total = item.leaves().len();
    let on_toggle = move |_| {
        let is_full = count() == total;
        granted.update(|granted| {
            for id in item.leaves() {
                if is_full {
                    granted.remove(id)
                } else {
                    granted.insert(id)
                };
            }
        });
    };
    view! {
        <div class="flex flex-col gap-3">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox
                    id=item.id
                    checked=Signal::derive(move || count() == total)
                    indeterminate=Signal::derive(move || (1..total).contains(&count()))
                    on_checked_change=on_toggle
                />
                <FieldLabel html_for=item.id class=if level == 0 { "font-semibold" } else { "text-sm" }>
                    {item.label}
                </FieldLabel>
            </Field>
            {(!item.children.is_empty())
                .then(|| {
                    let child = |item| view! { <PermissionRow item=item granted=granted level=level + 1 /> };
                    view! {
                        <div class="ml-7 flex flex-col gap-3">{item.children.iter().map(child).collect_view()}</div>
                    }
                })}
        </div>
    }
    .into_any()
}

#[component]
pub fn CCheckbox16() -> impl IntoView {
    let granted = RwSignal::new(HashSet::from(["view-users", "create-users", "view-roles"]));
    view! {
        <div class="mx-auto flex flex-col gap-3">
            <PermissionRow item=&PERMISSIONS granted=granted />
        </div>
    }
}
