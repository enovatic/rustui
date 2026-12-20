use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

use FilterValueType::{Boolean, Multiselect, Number, Select, Text};

/// Un attribut sous sa forme courte : libellé, nature et choix.
type Attribute = (&'static str, FilterValueType, &'static [&'static str]);

/// L'icône d'une feuille dit ce qu'elle demandera : un mot, un nombre, un choix.
fn type_icon(value_type: FilterValueType) -> AnyView {
    let icon = match value_type {
        Number => lucide::HASH_ICON,
        Select => lucide::LIST_ICON,
        Multiselect => lucide::TAGS_ICON,
        Boolean => lucide::SQUARE_CHECK_ICON,
        _ => lucide::TYPE_ICON,
    };
    view! { <Icon icon=icon /> }.into_any()
}

/// « Lifecycle stage » devient `lifecycle-stage`.
fn slugify(label: &str) -> String {
    let words = label.to_lowercase();
    words.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).collect::<Vec<_>>().join("-")
}

fn to_options(labels: &[&str]) -> Vec<FilterOption> {
    labels.iter().map(|label| FilterOption::new(slugify(label), *label)).collect()
}

fn leaf(label: &str, value_type: FilterValueType) -> FilterField {
    FilterField::new(slugify(label), label).value_type(value_type).icon(move || type_icon(value_type))
}

/// Une feuille depuis sa forme courte. `copy` numérote les répétitions.
fn to_field((label, value_type, options): Attribute, copy: usize) -> FilterField {
    let name = if copy > 1 { format!("{label} {copy}") } else { label.to_string() };
    let field = leaf(&name, value_type);
    if options.is_empty() { field } else { field.options(to_options(options)) }
}

/// Niveaux écrits à la main. Une branche s'ouvre et ne filtre jamais : « tout le nom » est une feuille de plus.
fn core() -> Vec<FilterField> {
    vec![
        FilterField::new("record-id", "Record ID")
            .keywords(["uuid", "primary key", "identifier"])
            .placeholder("8f14e45f")
            .icon(|| view! { <Icon icon=lucide::HASH_ICON /> }),
        FilterField::new("name", "Name").icon(|| view! { <Icon icon=lucide::USER_ICON /> }).fields([
            leaf("First", Text),
            leaf("Last", Text),
            leaf("Full", Text).keywords(["display name", "whole name"]),
        ]),
        FilterField::new("team", "Team").icon(|| view! { <Icon icon=lucide::USERS_ICON /> }).fields([
            leaf("Lead", Text).keywords(["manager", "owner", "reports to"]),
            leaf("Size", Number).keywords(["headcount", "seats"]),
            leaf("Department", Select).keywords(["function", "discipline"]).options(to_options(&[
                "Engineering",
                "Design",
                "Sales",
                "Marketing",
                "Support",
                "Finance",
            ])),
            leaf("Region", Select).keywords(["territory", "market"]).options(to_options(&[
                "North America",
                "EMEA",
                "APAC",
                "LATAM",
            ])),
        ]),
        FilterField::new("location", "Primary location").icon(|| view! { <Icon icon=lucide::MAP_PIN_ICON /> }).fields(
            [
                leaf("City", Text).keywords(["town"]),
                leaf("Country", Text).keywords(["market"]),
                leaf("Postcode", Text).placeholder("SW1A").keywords(["zip", "postal code", "zip code"]),
            ],
        ),
    ]
}

const ATTRIBUTES_PER_OBJECT: usize = 250;

/// Attributs communs, répétés pour remplir un niveau.
const GENERIC: [Attribute; 6] = [
    ("Owner", Text, &[]),
    ("Source", Select, &["Organic", "Paid", "Referral", "Event", "Outbound"]),
    ("Health score", Number, &[]),
    ("Tags", Multiselect, &["Beta", "Churn risk", "Expansion", "VIP"]),
    ("External ID", Text, &[]),
    ("Archived", Boolean, &[]),
];

/// Attributs propres à chaque objet, en tête de son niveau.
const OBJECTS: [(&str, [Attribute; 4]); 8] = [
    (
        "Person",
        [
            ("Lifecycle stage", Select, &["Subscriber", "Lead", "Qualified", "Opportunity", "Customer", "Churned"]),
            ("Job title", Text, &[]),
            ("Lead score", Number, &[]),
            ("Email opt in", Boolean, &[]),
        ],
    ),
    (
        "Company",
        [
            ("Industry", Select, &["Software", "Retail", "Finance", "Healthcare", "Manufacturing"]),
            ("Employees", Number, &[]),
            ("Domain", Text, &[]),
            ("Publicly listed", Boolean, &[]),
        ],
    ),
    (
        "Deal",
        [
            ("Stage", Select, &["Discovery", "Demo", "Proposal", "Negotiation", "Won", "Lost"]),
            ("Amount", Number, &[]),
            ("Close quarter", Select, &["Q1", "Q2", "Q3", "Q4"]),
            ("Forecast committed", Boolean, &[]),
        ],
    ),
    (
        "Ticket",
        [
            ("Severity", Select, &["Sev 1", "Sev 2", "Sev 3", "Sev 4"]),
            ("Queue", Select, &["Billing", "Onboarding", "Bugs", "How to"]),
            ("First response minutes", Number, &[]),
            ("Breached SLA", Boolean, &[]),
        ],
    ),
    (
        "Invoice",
        [
            ("Status", Select, &["Draft", "Open", "Paid", "Overdue", "Void"]),
            ("Total", Number, &[]),
            ("Currency", Select, &["USD", "EUR", "GBP", "JPY"]),
            ("Auto charge", Boolean, &[]),
        ],
    ),
    (
        "Campaign",
        [
            ("Channel", Select, &["Email", "Paid search", "Paid social", "Webinar", "Field event"]),
            ("Budget", Number, &[]),
            ("Audience", Multiselect, &["Trial", "Free", "Paid", "Partner"]),
            ("Running", Boolean, &[]),
        ],
    ),
    (
        "Product",
        [
            ("Category", Select, &["Hardware", "Software", "Service", "Add on"]),
            ("Price", Number, &[]),
            ("SKU", Text, &[]),
            ("In catalogue", Boolean, &[]),
        ],
    ),
    (
        "Workspace",
        [
            ("Plan", Select, &["Free", "Pro", "Business", "Enterprise"]),
            ("Seats", Number, &[]),
            ("Data region", Select, &["US east", "EU west", "AP south"]),
            ("SSO enforced", Boolean, &[]),
        ],
    ),
];

/// Huit objets de 250 attributs : seules les lignes visibles du menu sont dans la page.
fn custom_fields() -> FilterField {
    let objects = OBJECTS.map(|(object, own)| {
        let attributes = (0..ATTRIBUTES_PER_OBJECT).map(|index| match index.checked_sub(own.len()) {
            None => to_field(own[index], 1),
            Some(position) => to_field(GENERIC[position % GENERIC.len()], position / GENERIC.len() + 1),
        });
        FilterField::new(slugify(object), object).count(ATTRIBUTES_PER_OBJECT).fields(attributes)
    });
    FilterField::new("custom", "Custom fields")
        .count(OBJECTS.len() * ATTRIBUTES_PER_OBJECT)
        .icon(|| view! { <Icon icon=lucide::LAYERS_ICON /> })
        .fields(objects)
}

#[component]
pub fn CFilters2() -> impl IntoView {
    let query =
        RwSignal::new(FilterQuery::new([
            FilterRule::new("seed-1", ["custom", "person", "lifecycle-stage"], "is").value("customer")
        ]));
    let fields = core().into_iter().chain([custom_fields()]).collect::<Vec<_>>();
    view! {
        <Filters
            fields=fields
            query=query
            on_query_change=move |change: FilterChange| query.set(change.query)
            show_clear=true
        />
    }
}
