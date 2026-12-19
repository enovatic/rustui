//! Choix des colonnes affichées : d'après `data-grid-column-visibility.tsx` (MIT, ReUI).

use super::header::column_choices;
use super::use_data_grid;
use crate::As;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuLabel, DropdownMenuTrigger,
};
use crate::overlay::Align;
use leptos::prelude::*;

/// Menu qui affiche ou masque chaque colonne. Le contenu du composant est celui du bouton.
#[component]
pub fn DataGridColumnVisibility(
    /// Bouton qui ouvre le menu, par exemple [`button_as`](crate::button_as).
    #[prop(into, optional)]
    trigger: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let grid = use_data_grid();
    let trigger = trigger.unwrap_or_else(As::button);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=trigger>{children.map(|children| children())}</DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="min-w-[150px]">
                <DropdownMenuGroup>
                    <DropdownMenuLabel class="font-medium">
                        {move || grid.i18n.get().toggle_columns}
                    </DropdownMenuLabel>
                    {column_choices(grid)}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
