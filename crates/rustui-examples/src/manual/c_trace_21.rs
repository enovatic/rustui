use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const DOMAIN: &str = "mail.northwind.dev";

#[derive(Clone, Copy)]
struct Record {
    label: &'static str,
    kind: &'static str,
    name: &'static str,
    value: &'static str,
}

const RECORDS: [Record; 3] = [
    Record { label: "SPF", kind: "TXT", name: "mail", value: "v=spf1 include:_spf.mailer.dev ~all" },
    Record { label: "DKIM", kind: "CNAME", name: "k1._domainkey.mail", value: "k1.dkim.mailer.dev" },
    Record {
        label: "DMARC",
        kind: "TXT",
        name: "_dmarc.mail",
        value: "v=DMARC1; p=none; rua=mailto:dmarc@northwind.dev",
    },
];

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Checking,
    Partial,
    Rechecking,
    Ready,
}

#[component]
pub fn CTrace21() -> impl IntoView {
    let phase = RwSignal::new(Phase::Checking);
    let status_ref = NodeRef::<html::P>::new();
    let clipboard = use_clipboard(Duration::from_millis(1500));
    let last_copied = RwSignal::new(None::<&'static str>);
    // Sans accès au presse-papiers, rien n'est annoncé ; la valeur entière reste dans l'infobulle de la cellule.
    let copied = move || last_copied.get().filter(|_| clipboard.copied());
    Effect::new(move |_| {
        let next = match phase.get() {
            Phase::Checking => Phase::Partial,
            Phase::Rechecking => Phase::Ready,
            _ => return,
        };
        if let Ok(timer) = set_timeout_with_handle(move || phase.set(next), Duration::from_millis(1600)) {
            on_cleanup(move || timer.clear());
        }
    });
    let is_checking = move || matches!(phase.get(), Phase::Checking | Phase::Rechecking);
    let on_recheck = move |_| {
        phase.set(Phase::Rechecking);
        // Le bouton se désactive : le focus passe à la ligne d'état.
        if let Some(status) = status_ref.get_untracked() {
            let _ = status.focus();
        }
    };
    let table_row = move |Record { label, kind, name, value }: Record| {
        let on_copy = move |_| {
            last_copied.set(Some(label));
            clipboard.copy(value);
        };
        view! {
            <TableRow>
                <TableCell class="py-1.5">{kind}</TableCell>
                <TableCell class="py-1.5">
                    <code class="block truncate text-xs">{name}</code>
                </TableCell>
                <TableCell class="py-1.5" attr:title=value>
                    <code class="block truncate text-xs">{value}</code>
                </TableCell>
                <TableCell class="py-1.5">
                    <Button
                        size=ButtonSize::IconXs
                        variant=ButtonVariant::Ghost
                        attr:aria-label=format!("Copy the {label} value")
                        on:click=on_copy
                    >
                        <Icon icon=Signal::derive(move || {
                            if copied() == Some(label) { lucide::CHECK_ICON } else { lucide::COPY_ICON }
                        }) />
                    </Button>
                </TableCell>
            </TableRow>
        }
    };
    let check_row = move |(index, Record { label, name, .. }): (usize, Record)| {
        // Deux des trois enregistrements répondent à la première vérification.
        let is_found = move || match phase.get() {
            Phase::Partial => index < 2,
            phase => phase == Phase::Ready,
        };
        let status = Signal::derive(move || match (is_checking(), is_found()) {
            (true, _) => Some(TraceLineStatus::Pending),
            (_, true) => None,
            _ => Some(TraceLineStatus::Error),
        });
        let title = move || match (is_checking(), is_found()) {
            (true, _) => format!("Look up {label}"),
            (_, true) => format!("{label} resolves"),
            _ => format!("{label} not found on {name}"),
        };
        view! {
            <TraceLine status=status>
                <TraceTitle>{title}</TraceTitle>
            </TraceLine>
        }
    };
    let check_status = Signal::derive(move || match phase.get() {
        Phase::Checking | Phase::Rechecking => Some(TraceLineStatus::Running),
        Phase::Partial => Some(TraceLineStatus::Error),
        Phase::Ready => None,
    });
    let is_ready = move || phase.get() == Phase::Ready;
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::LIST_ICON />
                            </TraceIcon>
                            <TraceTitle>"Add " {RECORDS.len()} " records at your DNS provider"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Card class="p-0">
                            <CardContent class="p-0">
                                <Table class="table-fixed">
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead class="h-8 w-16">"Type"</TableHead>
                                            <TableHead class="h-8 w-28">"Name"</TableHead>
                                            <TableHead class="h-8">"Value"</TableHead>
                                            <TableHead class="h-8 w-9">
                                                <span class="sr-only">"Copy"</span>
                                            </TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>{RECORDS.map(table_row).collect_view()}</TableBody>
                                </Table>
                            </CardContent>
                        </Card>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=check_status>
                            <TraceIcon>
                                <Icon icon=lucide::SEARCH_ICON />
                            </TraceIcon>
                            <TraceTitle>
                                {move || match phase.get() {
                                    Phase::Checking | Phase::Rechecking => "Checking DNS for the records",
                                    Phase::Ready => "Verified all 3 records",
                                    Phase::Partial => "Found 2 of 3 records, DMARC is missing",
                                }}
                            </TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{RECORDS.into_iter().enumerate().map(check_row).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceLine status=Signal::derive(move || (!is_ready()).then_some(TraceLineStatus::Pending))>
                    <TraceIcon>
                        <Icon icon=lucide::SEND_ICON />
                    </TraceIcon>
                    <TraceTitle>
                        {move || format!("{} {DOMAIN}", if is_ready() { "Ready to send from" } else { "Start sending from" })}
                    </TraceTitle>
                </TraceLine>
            </Trace>
            <div class="flex items-center gap-3">
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=Signal::derive(move || phase.get() != Phase::Partial)
                    on:click=on_recheck
                >
                    "Check DNS again"
                </Button>
                <p
                    node_ref=status_ref
                    role="status"
                    tabindex="-1"
                    class="text-muted-foreground min-w-0 text-xs outline-none"
                >
                    {move || match phase.get() {
                        Phase::Checking | Phase::Rechecking => "Checking",
                        Phase::Partial => "DNS changes can take up to an hour",
                        Phase::Ready => "Domain verified",
                    }}
                </p>
            </div>
            <p role="status" class="sr-only">
                {move || copied().map(|label| format!("Copied the {label} value"))}
            </p>
        </div>
    }
}
