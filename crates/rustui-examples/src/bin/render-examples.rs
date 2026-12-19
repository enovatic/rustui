//! Rend chaque exemple en HTML (JSON `{ id: html }`) pour la comparaison avec React.
use leptos::prelude::*;
use rustui::Date;
use rustui::date::{TimeZone, Wall, provide_now, provide_today};
use std::collections::BTreeMap;

fn main() {
    let html: BTreeMap<_, _> = rustui_examples::EXAMPLES
        .iter()
        .map(|(id, _, view)| {
            let owner = Owner::new_root(None);
            // Même date que pour les exemples React : voir tools/parity/clock.mjs.
            let today = Date::new(2026, 12, 17).expect("date valide");
            (
                *id,
                owner.with(|| {
                    provide_today(today);
                    provide_now(TimeZone::LOCAL.moment(Wall::new(today, 10, 0)));
                    view().to_html()
                }),
            )
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&html).expect("HTML sérialisable"));
}
