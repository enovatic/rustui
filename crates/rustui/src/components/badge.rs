use super::generated::{
    BadgeRadius, BadgeSize, BadgeVariant, IconTileRadius, IconTileSize, IconTileVariant, badge_variants,
    icon_tile_variants,
};
use crate::{As, cn};
use leptos::prelude::*;

#[component]
pub fn Badge(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<BadgeVariant>,
    #[prop(into, optional)] size: MaybeProp<BadgeSize>,
    #[prop(into, optional)] radius: MaybeProp<BadgeRadius>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::span)
        .slot("badge")
        .class(Signal::derive(move || {
            cn!(badge_variants(variant.get(), size.get(), radius.get()), class.get().unwrap_or_default())
        }))
        .view(children)
}

#[component]
pub fn IconTile(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<IconTileVariant>,
    #[prop(into, optional)] size: MaybeProp<IconTileSize>,
    #[prop(into, optional)] radius: MaybeProp<IconTileRadius>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let name = |value: &'static str| Some(value.to_string());
    render
        .unwrap_or_else(As::span)
        .slot("icon-tile")
        .attrs([
            ("data-variant", Signal::derive(move || name(variant.get().unwrap_or_default().as_str()))),
            ("data-size", Signal::derive(move || name(size.get().unwrap_or_default().as_str()))),
        ])
        .class(Signal::derive(move || {
            cn!(icon_tile_variants(variant.get(), size.get(), radius.get()), class.get().unwrap_or_default())
        }))
        .view(children)
}
