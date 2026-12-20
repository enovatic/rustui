use leptos::prelude::*;
use rustui::*;

fn catalog() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("electronics", "Electronics").children([
            CascaderNode::new("audio", "Audio").children([
                CascaderNode::new("headphones", "Headphones"),
                CascaderNode::new("earbuds", "Earbuds"),
                CascaderNode::new("speakers", "Speakers"),
                CascaderNode::new("speaker-stands", "Speaker stands"),
                CascaderNode::new("microphones", "Microphones"),
                CascaderNode::new("turntables", "Turntables"),
            ]),
            CascaderNode::new("phones", "Phones & tablets").children([
                CascaderNode::new("smartphones", "Smartphones"),
                CascaderNode::new("tablets", "Tablets"),
                CascaderNode::new("phone-cases", "Phone cases"),
                CascaderNode::new("phone-chargers", "Chargers"),
                CascaderNode::new("screen-protectors", "Screen protectors"),
            ]),
            CascaderNode::new("computers", "Computers").children([
                CascaderNode::new("laptops", "Laptops"),
                CascaderNode::new("monitors", "Monitors"),
                CascaderNode::new("monitor-stands", "Monitor stands"),
                CascaderNode::new("keyboards", "Keyboards"),
                CascaderNode::new("laptop-sleeves", "Laptop sleeves"),
            ]),
            CascaderNode::new("cameras", "Cameras").children([
                CascaderNode::new("mirrorless", "Mirrorless cameras"),
                CascaderNode::new("lenses", "Lenses"),
                CascaderNode::new("tripods", "Tripods"),
                CascaderNode::new("camera-chargers", "Chargers"),
            ]),
        ]),
        CascaderNode::new("home", "Home & kitchen").children([
            CascaderNode::new("kitchen", "Kitchen").children([
                CascaderNode::new("cookware", "Cookware"),
                CascaderNode::new("knives", "Knives"),
                CascaderNode::new("small-appliances", "Small appliances"),
                CascaderNode::new("food-storage", "Food storage"),
            ]),
            CascaderNode::new("furniture", "Furniture").children([
                CascaderNode::new("desks", "Desks"),
                CascaderNode::new("office-chairs", "Office chairs"),
                CascaderNode::new("bookcases", "Bookcases"),
                CascaderNode::new("tv-stands", "TV stands"),
            ]),
            CascaderNode::new("lighting", "Lighting").children([
                CascaderNode::new("desk-lamps", "Desk lamps"),
                CascaderNode::new("floor-lamps", "Floor lamps"),
                CascaderNode::new("smart-bulbs", "Smart bulbs"),
            ]),
        ]),
        CascaderNode::new("sports", "Sports & outdoors").children([
            CascaderNode::new("cycling", "Cycling").children([
                CascaderNode::new("bikes", "Bikes"),
                CascaderNode::new("helmets", "Helmets"),
                CascaderNode::new("bike-lights", "Bike lights"),
                CascaderNode::new("phone-mounts", "Phone mounts"),
            ]),
            CascaderNode::new("camping", "Camping").children([
                CascaderNode::new("tents", "Tents"),
                CascaderNode::new("sleeping-bags", "Sleeping bags"),
                CascaderNode::new("headlamps", "Headlamps"),
                CascaderNode::new("camp-stoves", "Camp stoves"),
            ]),
            CascaderNode::new("fitness", "Fitness").children([
                CascaderNode::new("yoga-mats", "Yoga mats"),
                CascaderNode::new("dumbbells", "Dumbbells"),
                CascaderNode::new("fitness-trackers", "Fitness trackers"),
            ]),
        ]),
        CascaderNode::new("travel", "Travel").children([
            CascaderNode::new("luggage", "Luggage").children([
                CascaderNode::new("carry-on", "Carry-on suitcases"),
                CascaderNode::new("checked", "Checked suitcases"),
                CascaderNode::new("duffel-bags", "Duffel bags"),
            ]),
            CascaderNode::new("travel-accessories", "Travel accessories").children([
                CascaderNode::new("packing-cubes", "Packing cubes"),
                CascaderNode::new("travel-adapters", "Travel adapters"),
                CascaderNode::new("neck-pillows", "Neck pillows"),
            ]),
        ]),
        CascaderNode::new("office", "Office supplies").children([
            CascaderNode::new("notebooks", "Notebooks"),
            CascaderNode::new("pens", "Pens"),
            CascaderNode::new("desk-organizers", "Desk organizers"),
            CascaderNode::new("whiteboards", "Whiteboards"),
        ]),
        CascaderNode::new("toys", "Toys & games").children([
            CascaderNode::new("board-games", "Board games"),
            CascaderNode::new("puzzles", "Puzzles"),
            CascaderNode::new("building-sets", "Building sets"),
            CascaderNode::new("stem-kits", "STEM kits"),
        ]),
    ]
}

#[component]
pub fn CCascader21() -> impl IntoView {
    let value = RwSignal::new("headphones".to_string());
    view! {
        <div class="flex w-full justify-center p-4">
            <Field class="w-full max-w-xs">
                <FieldLabel html_for="category-trigger">"Category"</FieldLabel>
                <Cascader
                    items=catalog()
                    value=value
                    on_value_change=move |next| value.set(next)
                    search_scope=CascaderSearchScope::Global
                >
                    <CascaderTrigger
                        id="category-trigger"
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                            .with_class("w-full justify-between font-normal")
                    >
                        <CascaderValue placeholder="Select a category" />
                    </CascaderTrigger>
                    <CascaderContent class="w-(--anchor-width)">
                        <CascaderPanel>
                            <CascaderNav>
                                <CascaderInput placeholder="Search all categories..." />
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
                <FieldDescription>"Where shoppers find this product in the store."</FieldDescription>
            </Field>
        </div>
    }
}
