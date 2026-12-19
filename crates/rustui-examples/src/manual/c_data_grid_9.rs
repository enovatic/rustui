use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Item {
    id: &'static str,
    product: &'static str,
    category: &'static str,
    price: &'static str,
    quantity: u32,
}

const fn item(
    id: &'static str,
    product: &'static str,
    category: &'static str,
    price: &'static str,
    quantity: u32,
) -> Item {
    Item { id, product, category, price, quantity }
}

#[derive(Clone, Copy, PartialEq)]
struct Order {
    id: &'static str,
    customer: &'static str,
    email: &'static str,
    avatar: &'static str,
    total: &'static str,
    status: &'static str,
    variant: BadgeVariant,
    items: &'static [Item],
}

static ORDERS: [Order; 15] = [
    Order {
        id: "1",
        customer: "Alex Johnson",
        email: "alex@example.com",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        total: "$459.97",
        status: "Shipped",
        variant: BadgeVariant::PrimaryLight,
        items: &[
            item("1-1", "Wireless Headphones", "Electronics", "$199.99", 1),
            item("1-2", "Phone Case", "Accessories", "$99.99", 1),
            item("1-3", "Screen Protector", "Accessories", "$29.99", 2),
            item("1-4", "Charging Cable", "Electronics", "$19.99", 1),
            item("1-5", "Bluetooth Speaker", "Electronics", "$89.99", 1),
            item("1-6", "Phone Stand", "Accessories", "$39.99", 1),
            item("1-7", "Cable Management", "Accessories", "$19.99", 2),
            item("1-8", "Wireless Charger", "Electronics", "$49.99", 1),
            item("1-9", "Gaming Mouse", "Electronics", "$79.99", 1),
            item("1-10", "Gaming Keyboard", "Electronics", "$59.99", 1),
            item("1-11", "Mouse Pad", "Accessories", "$19.99", 1),
            item("1-12", "Desk Lamp", "Home", "$79.99", 1),
        ],
    },
    Order {
        id: "2",
        customer: "Sarah Chen",
        email: "sarah@example.com",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        total: "$249.48",
        status: "Processing",
        variant: BadgeVariant::InfoLight,
        items: &[
            item("2-1", "Running Shoes", "Sports", "$89.99", 1),
            item("2-2", "Sports Socks", "Sports", "$59.51", 1),
            item("2-3", "Water Bottle", "Sports", "$24.99", 1),
            item("2-4", "Fitness Tracker", "Electronics", "$74.99", 1),
        ],
    },
    Order {
        id: "3",
        customer: "Michael Rodriguez",
        email: "michael@example.com",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        total: "$189.97",
        status: "Delivered",
        variant: BadgeVariant::SuccessLight,
        items: &[
            item("3-1", "Coffee Mug", "Home", "$89.99", 1),
            item("3-2", "Coffee Beans", "Food", "$24.99", 1),
            item("3-3", "Coffee Grinder", "Home", "$49.99", 1),
            item("3-4", "Milk Frother", "Home", "$24.99", 1),
            item("3-5", "Coffee Filter", "Home", "$9.99", 1),
            item("3-6", "Sugar Bowl", "Home", "$19.99", 1),
            item("3-7", "Tea Set", "Home", "$39.99", 1),
            item("3-8", "Creamer", "Food", "$14.99", 1),
            item("3-9", "Coffee Table", "Furniture", "$199.99", 1),
            item("3-10", "Placemats", "Home", "$12.99", 1),
            item("3-11", "Napkins", "Home", "$7.99", 1),
            item("3-12", "Candles", "Home", "$16.99", 1),
            item("3-13", "Vase", "Home", "$29.99", 1),
            item("3-14", "Flowers", "Home", "$24.99", 1),
            item("3-15", "Table Runner", "Home", "$18.99", 1),
        ],
    },
    Order {
        id: "4",
        customer: "Emma Wilson",
        email: "emma@example.com",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        total: "$299.97",
        status: "Cancelled",
        variant: BadgeVariant::DestructiveLight,
        items: &[
            item("4-1", "Laptop Stand", "Electronics", "$99.99", 1),
            item("4-2", "Wireless Mouse", "Electronics", "$49.99", 1),
            item("4-3", "Keyboard", "Electronics", "$79.99", 1),
            item("4-4", "Monitor", "Electronics", "$69.99", 1),
            item("4-5", "Webcam", "Electronics", "$89.99", 1),
            item("4-6", "Microphone", "Electronics", "$59.99", 1),
            item("4-7", "Headphones", "Electronics", "$129.99", 1),
            item("4-8", "USB Hub", "Electronics", "$29.99", 1),
            item("4-9", "Cable Organizer", "Accessories", "$19.99", 1),
            item("4-10", "Desk Mat", "Office", "$24.99", 1),
        ],
    },
    Order {
        id: "5",
        customer: "David Kim",
        email: "david@example.com",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        total: "$179.97",
        status: "Pending",
        variant: BadgeVariant::WarningLight,
        items: &[
            item("5-1", "Desk Lamp", "Home", "$79.99", 1),
            item("5-2", "Desk Organizer", "Home", "$39.99", 1),
            item("5-3", "Notebook Set", "Office", "$29.99", 1),
            item("5-4", "Pen Set", "Office", "$29.99", 1),
            item("5-5", "Stapler", "Office", "$12.99", 1),
            item("5-6", "Paper Clips", "Office", "$4.99", 1),
            item("5-7", "Binder", "Office", "$8.99", 1),
            item("5-8", "Highlighter", "Office", "$6.99", 1),
            item("5-9", "Eraser", "Office", "$2.99", 1),
            item("5-10", "Ruler", "Office", "$3.99", 1),
            item("5-11", "Calculator", "Office", "$19.99", 1),
            item("5-12", "Calendar", "Office", "$14.99", 1),
            item("5-13", "Whiteboard", "Office", "$24.99", 1),
            item("5-14", "Markers", "Office", "$9.99", 1),
            item("5-15", "Push Pins", "Office", "$5.99", 1),
        ],
    },
    Order {
        id: "6",
        customer: "Aron Thompson",
        email: "lisa@example.com",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        total: "$329.95",
        status: "Shipped",
        variant: BadgeVariant::PrimaryLight,
        items: &[
            item("6-1", "Bluetooth Speaker", "Electronics", "$129.99", 1),
            item("6-2", "Phone Stand", "Accessories", "$39.99", 1),
            item("6-3", "Cable Management", "Accessories", "$19.99", 2),
            item("6-4", "Wireless Charger", "Electronics", "$49.99", 1),
            item("6-5", "Smart Watch", "Electronics", "$199.99", 1),
            item("6-6", "Fitness Band", "Electronics", "$79.99", 1),
            item("6-7", "Phone Case", "Accessories", "$24.99", 1),
            item("6-8", "Screen Protector", "Accessories", "$14.99", 1),
            item("6-9", "Car Mount", "Accessories", "$29.99", 1),
            item("6-10", "Power Bank", "Electronics", "$39.99", 1),
            item("6-11", "USB Cable", "Electronics", "$9.99", 1),
            item("6-12", "Adapter", "Electronics", "$19.99", 1),
            item("6-13", "Headphones", "Electronics", "$89.99", 1),
            item("6-14", "Earbuds", "Electronics", "$59.99", 1),
            item("6-15", "Microphone", "Electronics", "$49.99", 1),
        ],
    },
    Order {
        id: "7",
        customer: "James Brown",
        email: "james@example.com",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        total: "$159.96",
        status: "Processing",
        variant: BadgeVariant::InfoLight,
        items: &[
            item("7-1", "Gaming Mouse", "Electronics", "$79.99", 1),
            item("7-2", "Gaming Keyboard", "Electronics", "$59.99", 1),
            item("7-3", "Mouse Pad", "Accessories", "$19.99", 1),
            item("7-4", "Gaming Headset", "Electronics", "$99.99", 1),
            item("7-5", "Gaming Chair", "Furniture", "$299.99", 1),
            item("7-6", "Gaming Desk", "Furniture", "$199.99", 1),
            item("7-7", "RGB Strip", "Electronics", "$29.99", 1),
            item("7-8", "Controller", "Electronics", "$49.99", 1),
            item("7-9", "Gaming Monitor", "Electronics", "$399.99", 1),
            item("7-10", "Graphics Card", "Electronics", "$599.99", 1),
            item("7-11", "RAM", "Electronics", "$89.99", 1),
            item("7-12", "SSD", "Electronics", "$129.99", 1),
            item("7-13", "CPU", "Electronics", "$299.99", 1),
            item("7-14", "Motherboard", "Electronics", "$199.99", 1),
            item("7-15", "Power Supply", "Electronics", "$149.99", 1),
        ],
    },
    Order {
        id: "8",
        customer: "Maria Garcia",
        email: "maria@example.com",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        total: "$89.97",
        status: "Delivered",
        variant: BadgeVariant::SuccessLight,
        items: &[
            item("8-1", "Yoga Mat", "Sports", "$29.99", 1),
            item("8-2", "Water Bottle", "Sports", "$19.99", 1),
            item("8-3", "Resistance Bands", "Sports", "$39.99", 1),
            item("8-4", "Dumbbells", "Sports", "$49.99", 1),
            item("8-5", "Kettlebell", "Sports", "$59.99", 1),
            item("8-6", "Jump Rope", "Sports", "$14.99", 1),
            item("8-7", "Foam Roller", "Sports", "$24.99", 1),
            item("8-8", "Exercise Ball", "Sports", "$34.99", 1),
            item("8-9", "Yoga Block", "Sports", "$12.99", 1),
            item("8-10", "Stretching Strap", "Sports", "$9.99", 1),
            item("8-11", "Gym Towel", "Sports", "$7.99", 1),
            item("8-12", "Sports Bra", "Clothing", "$29.99", 1),
            item("8-13", "Workout Shorts", "Clothing", "$24.99", 1),
            item("8-14", "Running Shoes", "Sports", "$89.99", 1),
            item("8-15", "Protein Shaker", "Sports", "$12.99", 1),
        ],
    },
    Order {
        id: "9",
        customer: "Nick Johnson",
        email: "nick@example.com",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        total: "$199.98",
        status: "Cancelled",
        variant: BadgeVariant::DestructiveLight,
        items: &[
            item("9-1", "Smart Watch", "Electronics", "$199.99", 1),
            item("9-2", "Watch Band", "Accessories", "$29.99", 1),
            item("9-3", "Charging Dock", "Electronics", "$39.99", 1),
            item("9-4", "Screen Protector", "Accessories", "$14.99", 1),
            item("9-5", "Case", "Accessories", "$19.99", 1),
            item("9-6", "Strap", "Accessories", "$24.99", 1),
            item("9-7", "Cable", "Electronics", "$9.99", 1),
            item("9-8", "Adapter", "Electronics", "$12.99", 1),
            item("9-9", "Mount", "Accessories", "$16.99", 1),
            item("9-10", "Stand", "Accessories", "$22.99", 1),
            item("9-11", "Cover", "Accessories", "$8.99", 1),
            item("9-12", "Grip", "Accessories", "$11.99", 1),
            item("9-13", "Lens", "Accessories", "$6.99", 1),
            item("9-14", "Filter", "Accessories", "$4.99", 1),
            item("9-15", "Cleaning Kit", "Accessories", "$7.99", 1),
        ],
    },
    Order {
        id: "10",
        customer: "Liam Thompson",
        email: "liam@example.com",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        total: "$149.97",
        status: "Pending",
        variant: BadgeVariant::WarningLight,
        items: &[
            item("10-1", "Kitchen Knife Set", "Home", "$79.99", 1),
            item("10-2", "Cutting Board", "Home", "$29.99", 1),
            item("10-3", "Utensil Set", "Home", "$39.99", 1),
            item("10-4", "Dish Towels", "Home", "$12.99", 1),
            item("10-5", "Pot Holders", "Home", "$8.99", 1),
            item("10-6", "Trivet", "Home", "$14.99", 1),
            item("10-7", "Measuring Cups", "Home", "$16.99", 1),
            item("10-8", "Measuring Spoons", "Home", "$9.99", 1),
            item("10-9", "Mixing Bowls", "Home", "$24.99", 1),
            item("10-10", "Spatula", "Home", "$6.99", 1),
            item("10-11", "Whisk", "Home", "$4.99", 1),
            item("10-12", "Ladle", "Home", "$7.99", 1),
            item("10-13", "Tongs", "Home", "$11.99", 1),
            item("10-14", "Can Opener", "Home", "$13.99", 1),
            item("10-15", "Bottle Opener", "Home", "$5.99", 1),
        ],
    },
    Order {
        id: "11",
        customer: "Alex Johnson",
        email: "alex@example.com",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        total: "$279.96",
        status: "Shipped",
        variant: BadgeVariant::PrimaryOutline,
        items: &[
            item("11-1", "Office Chair", "Furniture", "$199.99", 1),
            item("11-2", "Desk Mat", "Office", "$19.99", 1),
            item("11-3", "Monitor Stand", "Electronics", "$59.99", 1),
            item("11-4", "Desk Lamp", "Office", "$39.99", 1),
            item("11-5", "Pen Holder", "Office", "$12.99", 1),
            item("11-6", "File Organizer", "Office", "$24.99", 1),
            item("11-7", "Stapler", "Office", "$16.99", 1),
            item("11-8", "Paper Clips", "Office", "$4.99", 1),
            item("11-9", "Binder", "Office", "$8.99", 1),
            item("11-10", "Highlighter", "Office", "$6.99", 1),
            item("11-11", "Eraser", "Office", "$2.99", 1),
            item("11-12", "Ruler", "Office", "$3.99", 1),
            item("11-13", "Calculator", "Office", "$19.99", 1),
            item("11-14", "Calendar", "Office", "$14.99", 1),
            item("11-15", "Whiteboard", "Office", "$24.99", 1),
        ],
    },
    Order {
        id: "12",
        customer: "Sarah Chen",
        email: "sarah@example.com",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        total: "$119.97",
        status: "Processing",
        variant: BadgeVariant::InfoLight,
        items: &[
            item("12-1", "Skincare Set", "Beauty", "$59.99", 1),
            item("12-2", "Face Mask", "Beauty", "$29.99", 1),
            item("12-3", "Moisturizer", "Beauty", "$29.99", 1),
            item("12-4", "Cleanser", "Beauty", "$19.99", 1),
            item("12-5", "Toner", "Beauty", "$24.99", 1),
            item("12-6", "Serum", "Beauty", "$39.99", 1),
            item("12-7", "Eye Cream", "Beauty", "$34.99", 1),
            item("12-8", "Sunscreen", "Beauty", "$16.99", 1),
            item("12-9", "Exfoliant", "Beauty", "$22.99", 1),
            item("12-10", "Lip Balm", "Beauty", "$7.99", 1),
            item("12-11", "Hand Cream", "Beauty", "$12.99", 1),
            item("12-12", "Body Lotion", "Beauty", "$18.99", 1),
            item("12-13", "Shampoo", "Beauty", "$14.99", 1),
            item("12-14", "Conditioner", "Beauty", "$14.99", 1),
            item("12-15", "Hair Mask", "Beauty", "$19.99", 1),
        ],
    },
    Order {
        id: "13",
        customer: "Michael Rodriguez",
        email: "michael@example.com",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        total: "$89.98",
        status: "Delivered",
        variant: BadgeVariant::SuccessLight,
        items: &[
            item("13-1", "T-Shirt", "Clothing", "$19.99", 2),
            item("13-2", "Jeans", "Clothing", "$49.99", 1),
            item("13-3", "Hoodie", "Clothing", "$39.99", 1),
            item("13-4", "Sweater", "Clothing", "$34.99", 1),
            item("13-5", "Jacket", "Clothing", "$79.99", 1),
            item("13-6", "Shorts", "Clothing", "$24.99", 1),
            item("13-7", "Pants", "Clothing", "$44.99", 1),
            item("13-8", "Dress", "Clothing", "$59.99", 1),
            item("13-9", "Skirt", "Clothing", "$29.99", 1),
            item("13-10", "Blouse", "Clothing", "$34.99", 1),
            item("13-11", "Socks", "Clothing", "$9.99", 1),
            item("13-12", "Underwear", "Clothing", "$14.99", 1),
            item("13-13", "Hat", "Clothing", "$19.99", 1),
            item("13-14", "Scarf", "Clothing", "$16.99", 1),
            item("13-15", "Gloves", "Clothing", "$12.99", 1),
        ],
    },
    Order {
        id: "14",
        customer: "Emma Wilson",
        email: "emma@example.com",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        total: "$199.97",
        status: "Shipped",
        variant: BadgeVariant::PrimaryLight,
        items: &[
            item("14-1", "Tablet", "Electronics", "$199.99", 1),
            item("14-2", "Tablet Case", "Accessories", "$29.99", 1),
            item("14-3", "Screen Protector", "Accessories", "$14.99", 1),
            item("14-4", "Stylus", "Accessories", "$39.99", 1),
            item("14-5", "Keyboard", "Electronics", "$79.99", 1),
            item("14-6", "Mouse", "Electronics", "$49.99", 1),
            item("14-7", "Charging Cable", "Electronics", "$19.99", 1),
            item("14-8", "Power Adapter", "Electronics", "$24.99", 1),
            item("14-9", "Stand", "Accessories", "$34.99", 1),
            item("14-10", "Mount", "Accessories", "$19.99", 1),
            item("14-11", "Cover", "Accessories", "$16.99", 1),
            item("14-12", "Grip", "Accessories", "$11.99", 1),
            item("14-13", "Lens", "Accessories", "$6.99", 1),
            item("14-14", "Filter", "Accessories", "$4.99", 1),
            item("14-15", "Cleaning Kit", "Accessories", "$7.99", 1),
        ],
    },
    Order {
        id: "15",
        customer: "David Kim",
        email: "david@example.com",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        total: "$159.96",
        status: "Pending",
        variant: BadgeVariant::WarningLight,
        items: &[
            item("15-1", "Gaming Headset", "Electronics", "$99.99", 1),
            item("15-2", "Gaming Controller", "Electronics", "$59.99", 1),
            item("15-3", "Gaming Mouse", "Electronics", "$79.99", 1),
            item("15-4", "Gaming Keyboard", "Electronics", "$129.99", 1),
            item("15-5", "Gaming Chair", "Furniture", "$299.99", 1),
            item("15-6", "Gaming Desk", "Furniture", "$199.99", 1),
            item("15-7", "RGB Strip", "Electronics", "$29.99", 1),
            item("15-8", "Mouse Pad", "Accessories", "$19.99", 1),
            item("15-9", "Gaming Monitor", "Electronics", "$399.99", 1),
            item("15-10", "Graphics Card", "Electronics", "$599.99", 1),
            item("15-11", "RAM", "Electronics", "$89.99", 1),
            item("15-12", "SSD", "Electronics", "$129.99", 1),
            item("15-13", "CPU", "Electronics", "$299.99", 1),
            item("15-14", "Motherboard", "Electronics", "$199.99", 1),
            item("15-15", "Power Supply", "Electronics", "$149.99", 1),
        ],
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

/// Grid placed under an open order.
fn items_grid(items: &'static [Item]) -> impl IntoView {
    let columns = vec![
        DataColumn::new("productName", |item: &Item| item.product)
            .header_view(|column| view! { <DataGridColumnHeader title="Product" column=column /> })
            .size(200.0),
        DataColumn::new("category", |item: &Item| item.category)
            .header_view(|column| view! { <DataGridColumnHeader title="Category" column=column /> })
            .size(120.0),
        DataColumn::new("price", |item: &Item| item.price)
            .header_view(|column| view! { <DataGridColumnHeader title="Price" column=column /> })
            .size(100.0),
        DataColumn::new("quantity", |item: &Item| item.quantity)
            .header_view(|column| view! { <DataGridColumnHeader title="Qty" column=column /> })
            .size(80.0),
    ];
    let table = DataTable::builder(columns, items.to_vec()).row_id(|item| item.id.to_string()).page_size(5).build();
    view! {
        <div class="bg-background min-w-0">
            <DataGrid table=table record_count=items.len()>
                <div class="w-full min-w-0 space-y-2.5 p-3 pl-12">
                    <Card class="p-0">
                        <DataGridContainer class="min-w-0">
                            <DataGridScrollArea class="min-w-0">
                                <DataGridTable />
                            </DataGridScrollArea>
                        </DataGridContainer>
                    </Card>
                    <DataGridPagination class="pb-1.5" />
                </div>
            </DataGrid>
        </div>
    }
}

fn toggle(row: DataRow<Order>) -> impl IntoView {
    row.can_expand().then(|| {
        let row = StoredValue::new(row);
        let is_open = move || row.with_value(|row| row.is_expanded());
        view! {
            <Button
                on:click=move |_| row.with_value(|row| row.toggle_expanded())
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                class="opacity-70 hover:bg-transparent hover:opacity-100"
                attr:aria-label=move || if is_open() { "Collapse order items" } else { "Expand order items" }
            >
                {move || {
                    let icon = if is_open() { lucide::CHEVRON_UP_ICON } else { lucide::CHEVRON_DOWN_ICON };
                    view! { <Icon icon=icon decorative=false attr:aria-hidden="true" /> }
                }}
            </Button>
        }
    })
}

#[component]
pub fn CDataGrid9() -> impl IntoView {
    let columns = vec![
        DataColumn::display("expand")
            .cell(toggle)
            .size(25.0)
            .resizable(false)
            .expanded_content(|row| items_grid(row.original().items)),
        DataColumn::new("customer", |order: &Order| order.customer)
            .header_view(|column| view! { <DataGridColumnHeader title="Customer" visibility=true column=column /> })
            .cell(|row| {
                let order = *row.original();
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-8">
                            <AvatarImage src=order.avatar alt=order.customer />
                            <AvatarFallback>{initials(order.customer)}</AvatarFallback>
                        </Avatar>
                        <div class="space-y-px">
                            <div class="text-foreground font-medium">{order.customer}</div>
                            <div class="text-muted-foreground">{order.email}</div>
                        </div>
                    </div>
                }
            })
            .size(200.0),
        DataColumn::new("items", |order: &Order| order.items.len() as u32)
            .header_view(|column| view! { <DataGridColumnHeader title="Items" visibility=true column=column /> })
            .cell(|row| {
                let count = row.original().items.len();
                view! {
                    <div
                        class="text-foreground hover:text-primary cursor-pointer text-sm font-medium"
                        on:click=move |_| row.toggle_expanded()
                    >
                        {count}
                        " "
                        {if count == 1 { "item" } else { "items" }}
                    </div>
                }
            })
            .size(120.0),
        DataColumn::new("total", |order: &Order| order.total)
            .header_view(|column| view! { <DataGridColumnHeader title="Total" visibility=true column=column /> })
            .size(100.0),
        DataColumn::new("status", |order: &Order| order.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" visibility=true column=column /> })
            .cell(|row| {
                let order = *row.original();
                view! { <Badge variant=order.variant>{order.status}</Badge> }
            })
            .size(120.0),
    ];
    let table = DataTable::builder(columns, ORDERS.to_vec())
        .row_id(|order| order.id.to_string())
        .page_size(5)
        .can_expand(|order| !order.items.is_empty())
        .build();
    let layout = DataGridLayout {
        columns_pinnable: true,
        columns_movable: true,
        columns_visibility: true,
        ..Default::default()
    };
    view! {
        <DataGrid table=table record_count=ORDERS.len() layout=layout>
            <div class="w-full space-y-2.5">
                <Card class="p-0">
                    <DataGridContainer>
                        <DataGridScrollArea>
                            <DataGridTable />
                        </DataGridScrollArea>
                    </DataGridContainer>
                </Card>
                <DataGridPagination />
            </div>
        </DataGrid>
    }
}
