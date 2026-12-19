// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/field.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use super::super::Label;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `FieldOrientation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}

impl FieldOrientation {
    pub const ALL: &'static [Self] = &[Self::Vertical, Self::Horizontal, Self::Responsive];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Responsive => "responsive",
        }
    }
}

/// Valeurs de `FieldLegendVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldLegendVariant {
    Legend,
    Label,
}

impl FieldLegendVariant {
    pub const ALL: &'static [Self] = &[Self::Legend, Self::Label];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Legend => "legend",
            Self::Label => "label",
        }
    }
}

/// Classes de base et de variantes (équivalent de `fieldVariants`), avant fusion.
pub fn field_variants(orientation: Option<FieldOrientation>) -> String {
    let orientation = match orientation.unwrap_or_default() {
        FieldOrientation::Vertical => "cn-field-orientation-vertical flex-col *:w-full [&>.sr-only]:w-auto",
        FieldOrientation::Horizontal => {
            "cn-field-orientation-horizontal flex-row items-center has-[>[data-slot=field-content]]:items-start *:data-[slot=field-label]:flex-auto has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px"
        }
        FieldOrientation::Responsive => {
            "cn-field-orientation-responsive flex-col *:w-full @md/field-group:flex-row @md/field-group:items-center @md/field-group:*:w-auto @md/field-group:has-[>[data-slot=field-content]]:items-start @md/field-group:*:data-[slot=field-label]:flex-auto [&>.sr-only]:w-auto @md/field-group:has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px"
        }
    };
    ["cn-field group/field flex w-full", orientation].join(" ")
}

#[component]
pub fn FieldSet(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "field-set")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <fieldset data-slot=data_slot class=move || cn!("cn-field-set flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </fieldset>
        }
}

#[component]
pub fn FieldLegend(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<FieldLegendVariant>,
    #[prop(default = "field-legend")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <legend data-slot=data_slot data-variant=move || Some(variant.get().unwrap_or(FieldLegendVariant::Legend)).map(|v| v.as_str()) class=move || cn!("cn-field-legend", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </legend>
        }
}

#[component]
pub fn FieldGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "field-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-field-group group/field-group @container/field-group flex w-full flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn Field(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] orientation: MaybeProp<FieldOrientation>,
    #[prop(default = "field")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div role="group" data-slot=data_slot data-orientation=move || Some(orientation.get().unwrap_or(FieldOrientation::Vertical)).map(|v| v.as_str()) class=move || cn!(field_variants(Some(orientation.get().unwrap_or(FieldOrientation::Vertical))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FieldContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "field-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-field-content group/field-content flex flex-1 flex-col leading-snug", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FieldLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ décrit par ce libellé.
    #[prop(into, optional)]
    html_for: MaybeProp<String>,
    #[prop(default = "field-label")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <Label data_slot=data_slot class=Signal::derive(move || cn!("cn-field-label group/field-label peer/field-label flex w-fit", "has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col", class.get().unwrap_or_default())) html_for=html_for>
    {children.map(|c| c())}
    </Label>
        }
}

#[component]
pub fn FieldTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "field-label")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-field-title flex w-fit items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FieldDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "field-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <p data-slot=data_slot class=move || cn!("cn-field-description leading-normal font-normal group-has-data-horizontal/field:text-balance", "last:mt-0 nth-last-2:-mt-1", "[&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </p>
        }
}
