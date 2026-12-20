use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::atomic::{AtomicUsize, Ordering};

// Logos des produits, d'après components/ui/svgs de ReUI (MIT). Ils portent leurs propres couleurs ;
// celui de GitHub, d'une seule teinte, existe en deux versions et `dark:` choisit au moment de peindre.
// Le dessin passe par `inner_html` : tachys 0.2.19 enveloppe d'un <g> en trop tout sous-arbre SVG statique
// placé sous un <svg> dynamique.
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn slack(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" viewBox="0 0 2447.6 2452.5" inner_html=r##"<g clip-rule="evenodd" fill-rule="evenodd"><path d="m897.4 0c-135.3.1-244.8 109.9-244.7 245.2-.1 135.3 109.5 245.1 244.8 245.2h244.8v-245.1c.1-135.3-109.5-245.1-244.9-245.3.1 0 .1 0 0 0m0 654h-652.6c-135.3.1-244.9 109.9-244.8 245.2-.2 135.3 109.4 245.1 244.7 245.3h652.7c135.3-.1 244.9-109.9 244.8-245.2.1-135.4-109.5-245.2-244.8-245.3z" fill="#36c5f0"></path><path d="m2447.6 899.2c.1-135.3-109.5-245.1-244.8-245.2-135.3.1-244.9 109.9-244.8 245.2v245.3h244.8c135.3-.1 244.9-109.9 244.8-245.3zm-652.7 0v-654c.1-135.2-109.4-245-244.7-245.2-135.3.1-244.9 109.9-244.8 245.2v654c-.2 135.3 109.4 245.1 244.7 245.3 135.3-.1 244.9-109.9 244.8-245.3z" fill="#2eb67d"></path><path d="m1550.1 2452.5c135.3-.1 244.9-109.9 244.8-245.2.1-135.3-109.5-245.1-244.8-245.2h-244.8v245.2c-.1 135.2 109.5 245 244.8 245.2zm0-654.1h652.7c135.3-.1 244.9-109.9 244.8-245.2.2-135.3-109.4-245.1-244.7-245.3h-652.7c-135.3.1-244.9 109.9-244.8 245.2-.1 135.4 109.4 245.2 244.7 245.3z" fill="#ecb22e"></path><path d="m0 1553.2c-.1 135.3 109.5 245.1 244.8 245.2 135.3-.1 244.9-109.9 244.8-245.2v-245.2h-244.8c-135.3.1-244.9 109.9-244.8 245.2zm652.7 0v654c-.2 135.3 109.4 245.1 244.7 245.3 135.3-.1 244.9-109.9 244.8-245.2v-653.9c.2-135.3-109.4-245.1-244.7-245.3-135.4 0-244.9 109.8-244.8 245.1 0 0 0 .1 0 0" fill="#e01e5a"></path></g>"##></svg> }
}

fn github_light(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" viewBox="0 0 1024 1024" fill="none" inner_html=r##"<path fill="#1b1f23" fill-rule="evenodd" d="M512 0C229.12 0 0 229.12 0 512c0 226.56 146.56 417.92 350.08 485.76 25.6 4.48 35.2-10.88 35.2-24.32 0-12.16-.64-52.48-.64-95.36-128.64 23.68-161.92-31.36-172.16-60.16-5.76-14.72-30.72-60.16-52.48-72.32-17.92-9.6-43.52-33.28-.64-33.92 40.32-.64 69.12 37.12 78.72 52.48 46.08 77.44 119.68 55.68 149.12 42.24 4.48-33.28 17.92-55.68 32.64-68.48-113.92-12.8-232.96-56.96-232.96-252.8 0-55.68 19.84-101.76 52.48-137.6-5.12-12.8-23.04-65.28 5.12-135.68 0 0 42.88-13.44 140.8 52.48 40.96-11.52 84.48-17.28 128-17.28s87.04 5.76 128 17.28c97.92-66.56 140.8-52.48 140.8-52.48 28.16 70.4 10.24 122.88 5.12 135.68 32.64 35.84 52.48 81.28 52.48 137.6 0 196.48-119.68 240-233.6 252.8 18.56 16 34.56 46.72 34.56 94.72 0 68.48-.64 123.52-.64 140.8 0 13.44 9.6 29.44 35.2 24.32C877.44 929.92 1024 737.92 1024 512 1024 229.12 794.88 0 512 0" clip-rule="evenodd"></path>"##></svg> }
}

fn github_dark(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" viewBox="0 0 1024 1024" fill="none" inner_html=r##"<path fill-rule="evenodd" clip-rule="evenodd" d="M8 0C3.58 0 0 3.58 0 8C0 11.54 2.29 14.53 5.47 15.59C5.87 15.66 6.02 15.42 6.02 15.21C6.02 15.02 6.01 14.39 6.01 13.72C4 14.09 3.48 13.23 3.32 12.78C3.23 12.55 2.84 11.84 2.5 11.65C2.22 11.5 1.82 11.13 2.49 11.12C3.12 11.11 3.57 11.7 3.72 11.94C4.44 13.15 5.59 12.81 6.05 12.6C6.12 12.08 6.33 11.73 6.56 11.53C4.78 11.33 2.92 10.64 2.92 7.58C2.92 6.71 3.23 5.99 3.74 5.43C3.66 5.23 3.38 4.41 3.82 3.31C3.82 3.31 4.49 3.1 6.02 4.13C6.66 3.95 7.34 3.86 8.02 3.86C8.7 3.86 9.38 3.95 10.02 4.13C11.55 3.09 12.22 3.31 12.22 3.31C12.66 4.41 12.38 5.23 12.3 5.43C12.81 5.99 13.12 6.7 13.12 7.58C13.12 10.65 11.25 11.33 9.47 11.53C9.76 11.78 10.01 12.26 10.01 13.01C10.01 14.08 10 14.94 10 15.21C10 15.42 10.15 15.67 10.55 15.59C13.71 14.53 16 11.53 16 8C16 3.58 12.42 0 8 0Z" transform="scale(64)" fill="#ffff"></path>"##></svg> }
}

fn google_drive(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" viewBox="0 0 256 228" inner_html=r##"<path fill="#1E8E3E" d="M78.8 0 0 136.4l39.4 68.2 78.8-136.4L78.8 0Z"></path><path fill="#FABB05" d="M78.8 0h98.4L256 136.4h-78.8L98.4 0H78.8Z"></path><path fill="#4285F4" d="M39.4 204.6h157.2L256 136.4H98.4L39.4 204.6Z"></path><path fill="#34A853" d="M0 136.4h98.4l-59 68.2L0 136.4Z"></path><path fill="#1967D2" d="M177.2 136.4H256l-59.4 68.2-19.4-68.2Z"></path>"##></svg> }
}

fn dropbox(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" fill="none" viewBox="0 0 128 128" inner_html=r##"<path fill="#0061FE" d="M0 0h128v128H0z"></path><path fill="#F7F5F2" d="M43.7 32 23.404 44.75 43.701 57.5 64 44.75 84.3 57.5l20.298-12.75L84.299 32 64.002 44.75 43.7 32Zm0 51L23.404 70.25 43.701 57.5 64 70.25 43.702 83Zm20.302-12.75L84.299 57.5l20.298 12.75L84.299 83 64.002 70.25Zm0 29.75L43.7 87.25 64 74.5l20.3 12.75L64.002 100Z"></path>"##></svg> }
}

fn stripe(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" fill="none" viewBox="100 100 312 312" inner_html=r##"<path fill="#533afd" fill-rule="evenodd" d="m120 392 272-57.683V120l-272 58.357z" clip-rule="evenodd"></path>"##></svg> }
}

fn zoom(class: &'static str) -> impl IntoView {
    let id = format!("reui-zoom-gradient-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    view! { <svg class=class aria-hidden="true" preserveAspectRatio="xMidYMid" viewBox="0 0 256 256" inner_html=format!(r##"<defs><linearGradient id="{id}" x1="23.666%" x2="76.334%" y1="95.6118%" y2="4.3882%" ><stop offset=".00006%" stop-color="#0845BF"></stop><stop offset="19.11%" stop-color="#0950DE"></stop><stop offset="38.23%" stop-color="#0B59F6"></stop><stop offset="50%" stop-color="#0B5CFF"></stop><stop offset="67.32%" stop-color="#0E5EFE"></stop><stop offset="77.74%" stop-color="#1665FC"></stop><stop offset="86.33%" stop-color="#246FF9"></stop><stop offset="93.88%" stop-color="#387FF4"></stop><stop offset="100%" stop-color="#4F90EE"></stop></linearGradient></defs><path fill="url(#{id})" d="M256 128c0 13.568-1.024 27.136-3.328 40.192-6.912 43.264-41.216 77.568-84.48 84.48C155.136 254.976 141.568 256 128 256c-13.568 0-27.136-1.024-40.192-3.328-43.264-6.912-77.568-41.216-84.48-84.48C1.024 155.136 0 141.568 0 128c0-13.568 1.024-27.136 3.328-40.192 6.912-43.264 41.216-77.568 84.48-84.48C100.864 1.024 114.432 0 128 0c13.568 0 27.136 1.024 40.192 3.328 43.264 6.912 77.568 41.216 84.48 84.48C254.976 100.864 256 114.432 256 128Z"></path><path fill="#FFF" d="M204.032 207.872H75.008c-8.448 0-16.64-4.608-20.48-12.032-4.608-8.704-2.816-19.2 4.096-26.112l89.856-89.856H83.968c-17.664 0-32-14.336-32-32h118.784c8.448 0 16.64 4.608 20.48 12.032 4.608 8.704 2.816 19.2-4.096 26.112l-89.6 90.112h74.496c17.664 0 32 14.08 32 31.744Z"></path>"##)></svg> }
}

fn loom(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" viewBox="0 0 256 256" preserveAspectRatio="xMidYMid" inner_html=r##"<path fill="#625DF5" d="M256 113.765h-74.858l64.83-37.43-14.237-24.667-64.83 37.43 37.421-64.825-24.667-14.246-37.421 64.826V0h-28.476v74.86L76.326 10.027 51.667 24.266 89.096 89.09 24.265 51.668l-14.238 24.66 64.83 37.43H0v28.477h74.85l-64.823 37.43 14.238 24.667 64.824-37.423-37.43 64.825 24.667 14.239 37.429-64.832V256h28.476v-74.853l37.422 64.826 24.665-14.239-37.428-64.832 64.83 37.43 14.24-24.667-64.825-37.423h74.85v-28.477H256ZM128 166.73c-21.472 0-38.876-17.403-38.876-38.876 0-21.472 17.404-38.876 38.876-38.876 21.472 0 38.875 17.404 38.875 38.876 0 21.473-17.403 38.876-38.875 38.876Z"></path>"##></svg> }
}

fn discord(class: &'static str) -> impl IntoView {
    view! { <svg class=class aria-hidden="true" viewBox="0 0 256 199" preserveAspectRatio="xMidYMid" inner_html=r##"<path d="M216.856 16.597A208.502 208.502 0 0 0 164.042 0c-2.275 4.113-4.933 9.645-6.766 14.046-19.692-2.961-39.203-2.961-58.533 0-1.832-4.4-4.55-9.933-6.846-14.046a207.809 207.809 0 0 0-52.855 16.638C5.618 67.147-3.443 116.4 1.087 164.956c22.169 16.555 43.653 26.612 64.775 33.193A161.094 161.094 0 0 0 79.735 175.3a136.413 136.413 0 0 1-21.846-10.632 108.636 108.636 0 0 0 5.356-4.237c42.122 19.702 87.89 19.702 129.51 0a131.66 131.66 0 0 0 5.355 4.237 136.07 136.07 0 0 1-21.886 10.653c4.006 8.02 8.638 15.67 13.873 22.848 21.142-6.58 42.646-16.637 64.815-33.213 5.316-56.288-9.08-105.09-38.056-148.36ZM85.474 135.095c-12.645 0-23.015-11.805-23.015-26.18s10.149-26.2 23.015-26.2c12.867 0 23.236 11.804 23.015 26.2.02 14.375-10.148 26.18-23.015 26.18Zm85.051 0c-12.645 0-23.014-11.805-23.014-26.18s10.148-26.2 23.014-26.2c12.867 0 23.236 11.804 23.015 26.2 0 14.375-10.148 26.18-23.015 26.18Z" fill="#5865F2"></path>"##></svg> }
}

fn slack_logo() -> ViewFn {
    ViewFn::from(|| slack("size-4"))
}

fn github_logo() -> ViewFn {
    ViewFn::from(|| view! { {github_light("size-4 dark:hidden")} {github_dark("hidden size-4 dark:block")} })
}

fn drive_logo() -> ViewFn {
    ViewFn::from(|| google_drive("size-4"))
}

fn dropbox_logo() -> ViewFn {
    ViewFn::from(|| dropbox("size-4"))
}

fn stripe_logo() -> ViewFn {
    ViewFn::from(|| stripe("size-4"))
}

fn zoom_logo() -> ViewFn {
    ViewFn::from(|| zoom("size-4"))
}

fn loom_logo() -> ViewFn {
    ViewFn::from(|| loom("size-4"))
}

fn discord_logo() -> ViewFn {
    ViewFn::from(|| discord("size-4"))
}

// Le niveau du milieu est une sorte de chose et non un produit : il garde des icônes génériques.
fn channel_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::HASH_ICON class="size-4" /> })
}

fn message_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::MESSAGE_SQUARE_ICON class="size-4" /> })
}

fn folder_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FOLDER_ICON class="size-4" /> })
}

fn pull_request_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::GIT_PULL_REQUEST_ARROW_ICON class="size-4" /> })
}

fn issue_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BUG_ICON class="size-4" /> })
}

fn document_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FILE_TEXT_ICON class="size-4" /> })
}

fn payment_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CREDIT_CARD_ICON class="size-4" /> })
}

fn customer_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USERS_ICON class="size-4" /> })
}

fn invoice_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::RECEIPT_ICON class="size-4" /> })
}

fn meeting_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CALENDAR_ICON class="size-4" /> })
}

fn video_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::VIDEO_ICON class="size-4" /> })
}

fn sources() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("slack", "Slack").icon(slack_logo()).children([
            CascaderNode::new("slack.channels", "Channels").icon(channel_icon()).children([
                CascaderNode::new("slack.channels.product-launch", "#product-launch").icon(slack_logo()),
                CascaderNode::new("slack.channels.design-review", "#design-review").icon(slack_logo()),
                CascaderNode::new("slack.channels.incidents", "#incidents").icon(slack_logo()),
            ]),
            CascaderNode::new("slack.messages", "Direct messages").icon(message_icon()).children([
                CascaderNode::new("slack.messages.mentions", "Mentions").icon(slack_logo()),
                CascaderNode::new("slack.messages.saved", "Saved items").icon(slack_logo()),
            ]),
        ]),
        CascaderNode::new("github", "GitHub").icon(github_logo()).children([
            CascaderNode::new("github.repositories", "Repositories").icon(folder_icon()).children([
                CascaderNode::new("github.repositories.web", "reui/web").icon(github_logo()),
                CascaderNode::new("github.repositories.registry", "reui/registry").icon(github_logo()),
            ]),
            CascaderNode::new("github.pull-requests", "Pull requests").icon(pull_request_icon()).children([
                CascaderNode::new("github.pull-requests.review", "Awaiting review").icon(github_logo()),
                CascaderNode::new("github.pull-requests.merge", "Ready to merge").icon(github_logo()),
            ]),
            CascaderNode::new("github.issues", "Issues").icon(issue_icon()).children([
                CascaderNode::new("github.issues.assigned", "Assigned to me").icon(github_logo()),
                CascaderNode::new("github.issues.triage", "Triage backlog").icon(github_logo()),
            ]),
        ]),
        CascaderNode::new("drive", "Google Drive").icon(drive_logo()).children([
            CascaderNode::new("drive.shared", "Shared drives").icon(folder_icon()).children([
                CascaderNode::new("drive.shared.design", "Design").icon(drive_logo()),
                CascaderNode::new("drive.shared.marketing", "Marketing").icon(drive_logo()),
            ]),
            CascaderNode::new("drive.documents", "Documents").icon(document_icon()).children([
                CascaderNode::new("drive.documents.checklist", "Launch checklist").icon(drive_logo()),
                CascaderNode::new("drive.documents.guidelines", "Brand guidelines").icon(drive_logo()),
            ]),
        ]),
        CascaderNode::new("dropbox", "Dropbox").icon(dropbox_logo()).children([
            CascaderNode::new("dropbox.folders", "Team folders").icon(folder_icon()).children([
                CascaderNode::new("dropbox.folders.contracts", "Contracts").icon(dropbox_logo()),
                CascaderNode::new("dropbox.folders.photography", "Photography").icon(dropbox_logo()),
            ]),
            CascaderNode::new("dropbox.paper", "Paper docs").icon(document_icon()).children([
                CascaderNode::new("dropbox.paper.weekly", "Weekly notes").icon(dropbox_logo()),
                CascaderNode::new("dropbox.paper.retro", "Retro board").icon(dropbox_logo()),
            ]),
        ]),
        CascaderNode::new("stripe", "Stripe").icon(stripe_logo()).children([
            CascaderNode::new("stripe.payments", "Payments").icon(payment_icon()).children([
                CascaderNode::new("stripe.payments.charges", "Recent charges").icon(stripe_logo()),
                CascaderNode::new("stripe.payments.disputes", "Disputes").icon(stripe_logo()),
            ]),
            CascaderNode::new("stripe.customers", "Customers").icon(customer_icon()).children([
                CascaderNode::new("stripe.customers.subscribers", "Subscribers").icon(stripe_logo()),
                CascaderNode::new("stripe.customers.trials", "Trials").icon(stripe_logo()),
            ]),
            CascaderNode::new("stripe.invoices", "Invoices").icon(invoice_icon()).children([
                CascaderNode::new("stripe.invoices.drafts", "Drafts").icon(stripe_logo()),
                CascaderNode::new("stripe.invoices.overdue", "Past due").icon(stripe_logo()),
            ]),
        ]),
        CascaderNode::new("zoom", "Zoom").icon(zoom_logo()).children([
            CascaderNode::new("zoom.meetings", "Meetings").icon(meeting_icon()).children([
                CascaderNode::new("zoom.meetings.upcoming", "Upcoming").icon(zoom_logo()),
                CascaderNode::new("zoom.meetings.recurring", "Recurring").icon(zoom_logo()),
            ]),
            CascaderNode::new("zoom.recordings", "Recordings").icon(video_icon()).children([
                CascaderNode::new("zoom.recordings.cloud", "Cloud recordings").icon(zoom_logo()),
                CascaderNode::new("zoom.recordings.transcripts", "Transcripts").icon(zoom_logo()),
            ]),
        ]),
        CascaderNode::new("loom", "Loom").icon(loom_logo()).children([
            CascaderNode::new("loom.videos", "Videos").icon(video_icon()).children([
                CascaderNode::new("loom.videos.recent", "Recent recordings").icon(loom_logo()),
                CascaderNode::new("loom.videos.shared", "Shared with me").icon(loom_logo()),
            ]),
            CascaderNode::new("loom.spaces", "Spaces").icon(folder_icon()).children([
                CascaderNode::new("loom.spaces.engineering", "Engineering").icon(loom_logo()),
                CascaderNode::new("loom.spaces.sales", "Sales").icon(loom_logo()),
            ]),
        ]),
        CascaderNode::new("discord", "Discord").icon(discord_logo()).children([
            CascaderNode::new("discord.channels", "Channels").icon(channel_icon()).children([
                CascaderNode::new("discord.channels.announcements", "#announcements").icon(discord_logo()),
                CascaderNode::new("discord.channels.help", "#help").icon(discord_logo()),
            ]),
            CascaderNode::new("discord.members", "Members").icon(customer_icon()).children([
                CascaderNode::new("discord.members.moderators", "Moderators").icon(discord_logo()),
                CascaderNode::new("discord.members.joiners", "New joiners").icon(discord_logo()),
            ]),
        ]),
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Collapsed,
    Full,
    Tail,
    Leaf,
    Custom,
}

impl Format {
    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "collapsed" => Self::Collapsed,
            "full" => Self::Full,
            "tail" => Self::Tail,
            "leaf" => Self::Leaf,
            "custom" => Self::Custom,
            _ => return None,
        })
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Full => "full",
            Self::Tail => "tail",
            Self::Leaf => "leaf",
            Self::Custom => "custom",
        }
    }
}

/// Affichage libre : le logo du produit, le nom de la ressource et son identifiant.
#[component]
fn ResourceValue() -> impl IntoView {
    let selection = use_cascader_selection();
    move || {
        if selection.is_empty() {
            return view! { <span class="text-muted-foreground">"Select a resource"</span> }.into_any();
        }
        let path = selection.first_path();
        let brand = path.first().and_then(|brand| brand.icon.clone());
        let leaf = path.last().cloned();
        let slug = leaf.as_ref().map(|leaf| leaf.value.split('.').collect::<Vec<_>>().join("/"));
        view! {
            <span class="flex min-w-0 items-center gap-2">
                <span class="flex shrink-0 items-center">{brand.map(|icon| icon.run())}</span>
                <span class="flex min-w-0 flex-col items-start leading-tight">
                    <span class="truncate text-sm font-medium">{leaf.map(|leaf| leaf.label)}</span>
                    <span class="text-muted-foreground truncate font-mono text-[10px]">{slug}</span>
                </span>
            </span>
        }
        .into_any()
    }
}

#[component]
pub fn CCascader6() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let format = RwSignal::new(Format::Collapsed);
    let display = move || match format.get() {
        Format::Custom => view! { <ResourceValue /> }.into_any(),
        format => {
            let display = if format == Format::Leaf { CascaderValueDisplay::Leaf } else { CascaderValueDisplay::Path };
            let collapse = match format {
                Format::Full => CascaderCollapse::None,
                Format::Tail => CascaderCollapse::Start,
                _ => CascaderCollapse::Middle,
            };
            view! { <CascaderValue placeholder="Select a resource" display=display collapse=collapse max_segments=2 /> }
                .into_any()
        }
    };
    let on_format = move |next: Vec<String>| {
        if let Some(next) = next.first().and_then(|next| Format::parse(next)) {
            format.set(next);
        }
    };
    view! {
        <div class="flex w-full flex-col items-center p-4">
            <div class="flex w-full max-w-sm flex-col gap-4">
                <div class="min-h-12 w-full">
                    <Cascader items=sources() value=value on_value_change=move |next| value.set(next)>
                        <CascaderTrigger
                            attr:aria-label="Resource"
                            render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                                .with_class("h-auto min-h-9 w-full justify-between gap-2 py-1.5 font-normal")
                        >
                            {display}
                        </CascaderTrigger>
                        <CascaderContent class="w-72">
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
                <ToggleGroup
                    variant=ToggleVariant::Outline
                    size=ToggleSize::Sm
                    value=Signal::derive(move || vec![format.get().as_str().to_string()])
                    on_value_change=on_format
                    class="self-center"
                >
                    <ToggleGroupItem value="collapsed">"Collapsed"</ToggleGroupItem>
                    <ToggleGroupItem value="full">"Full"</ToggleGroupItem>
                    <ToggleGroupItem value="tail">"Tail"</ToggleGroupItem>
                    <ToggleGroupItem value="leaf">"Leaf"</ToggleGroupItem>
                    <ToggleGroupItem value="custom">"Headless"</ToggleGroupItem>
                </ToggleGroup>
            </div>
        </div>
    }
}
