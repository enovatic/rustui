//! Customer support: the queue, the conversation and the customer side by side, with replies that update the queue.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    /// The customer waits for us.
    Open,
    /// We wait for the customer.
    Waiting,
    Solved,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Channel {
    Email,
    Chat,
    Phone,
}

impl Channel {
    fn label(self) -> &'static str {
        match self {
            Self::Email => "E-mail",
            Self::Chat => "Chat",
            Self::Phone => "Appel",
        }
    }

    fn icon(self) -> IconData {
        match self {
            Self::Email => lucide::MAIL_ICON,
            Self::Chat => lucide::MESSAGE_CIRCLE_ICON,
            Self::Phone => lucide::PHONE_ICON,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Author {
    Customer,
    Agent,
    /// Read by the team only.
    Note,
}

#[derive(Clone, PartialEq)]
struct Reply {
    author: Author,
    at: String,
    text: String,
}

struct Customer {
    name: &'static str,
    initials: &'static str,
    city: &'static str,
    plan: &'static str,
    bike: &'static str,
    since: &'static str,
    /// Past requests: subject and date.
    history: &'static [(&'static str, &'static str)],
}

#[derive(Clone, PartialEq)]
struct Ticket {
    id: u32,
    customer: usize,
    subject: &'static str,
    channel: Channel,
    status: Status,
    urgent: bool,
    mine: bool,
    unread: bool,
    /// Minutes since the customer's last message.
    waiting: u32,
    replies: Vec<Reply>,
}

const CUSTOMERS: [Customer; 7] = [
    Customer {
        name: "Naoual Ziani",
        initials: "NZ",
        city: "Bruxelles",
        plan: "Cargo, mensuel",
        bike: "Tern GSD, n° 2217",
        since: "Mars 2024",
        history: &[("Pose du siège enfant", "2 oct."), ("Pneu crevé", "18 juin")],
    },
    Customer {
        name: "Ruben Claes",
        initials: "RC",
        city: "Anvers",
        plan: "Ville, annuel",
        bike: "Gazelle Ultimate, n° 0941",
        since: "Mai 2023",
        history: &[("Changement d'adresse", "7 sept.")],
    },
    Customer {
        name: "Emma Whitfield",
        initials: "EW",
        city: "Gand",
        plan: "Ville, mensuel",
        bike: "Gazelle Ultimate, n° 1388",
        since: "Novembre 2026",
        history: &[],
    },
    Customer {
        name: "Viktor Lindgren",
        initials: "VL",
        city: "Louvain",
        plan: "Speed, annuel",
        bike: "Stromer ST3, n° 0312",
        since: "Janvier 2025",
        history: &[("Bruit de frein", "21 nov."), ("Copie de facture", "3 mars")],
    },
    Customer {
        name: "Aïcha Benali",
        initials: "AB",
        city: "Bruxelles",
        plan: "Ville, mensuel",
        bike: "Gazelle Ultimate, n° 1102",
        since: "Août 2025",
        history: &[("Clé perdue", "12 nov.")],
    },
    Customer {
        name: "Piet Wouters",
        initials: "PW",
        city: "Malines",
        plan: "Cargo, annuel",
        bike: "Urban Arrow Family, n° 0087",
        since: "Février 2022",
        history: &[("Échange de batterie", "30 août"), ("Entretien annuel", "14 févr.")],
    },
    Customer {
        name: "Clara Moretti",
        initials: "CM",
        city: "Gand",
        plan: "Speed, mensuel",
        bike: "Stromer ST3, n° 0355",
        since: "Juin 2025",
        history: &[],
    },
];

/// Ticket, customer, subject, channel, status, urgent, mine, unread, minutes waiting and conversation.
type Row = (u32, usize, &'static str, Channel, Status, [bool; 3], u32, &'static [(Author, &'static str, &'static str)]);

const TICKETS: [Row; 7] = [
    (
        7312,
        0,
        "Batterie vide après 10 km",
        Channel::Chat,
        Status::Open,
        [true, true, false],
        12,
        &[
            (
                Author::Customer,
                "10:02",
                "Bonjour, depuis lundi ma batterie passe de 100 à 15 % en 10 km environ. J'emmène les enfants à l'école avec ce vélo, il me faut vite une solution.",
            ),
            (
                Author::Agent,
                "10:09",
                "Bonjour Naoual, désolée pour ce souci. Le vélo était-il dehors quand il a gelé le week-end dernier ?",
            ),
            (
                Author::Customer,
                "10:31",
                "Oui, il reste dans la cour. Rien d'autre n'a changé. Quelqu'un peut-il passer aujourd'hui ?",
            ),
        ],
    ),
    (
        7311,
        2,
        "Deux paiements en décembre",
        Channel::Email,
        Status::Open,
        [false, false, true],
        48,
        &[(
            Author::Customer,
            "09:55",
            "Bonjour, ma banque affiche deux paiements de 79 € le 1er décembre. Je n'ai qu'un vélo. Pouvez-vous vérifier et en rembourser un ?",
        )],
    ),
    (
        7308,
        3,
        "Le Stromer ne se déverrouille pas",
        Channel::Phone,
        Status::Open,
        [true, true, false],
        65,
        &[
            (
                Author::Note,
                "09:24",
                "Appel depuis la gare de Louvain. L'application affiche « vélo hors ligne ». Redémarrer le téléphone n'a rien changé.",
            ),
            (Author::Customer, "09:38", "Toujours bloqué. Je l'ai laissé à la gare et j'ai pris le bus."),
        ],
    ),
    (
        7304,
        1,
        "Suspendre l'abonnement en janvier",
        Channel::Email,
        Status::Open,
        [false, true, false],
        131,
        &[(
            Author::Customer,
            "08:32",
            "Bonjour, je serai à l'étranger du 4 au 29 janvier. Puis-je suspendre mon abonnement, et où déposer le vélo ?",
        )],
    ),
    (
        7301,
        5,
        "Nouvelle bâche pour la caisse",
        Channel::Email,
        Status::Waiting,
        [false, true, false],
        0,
        &[
            (Author::Customer, "Hier", "La fermeture de la bâche est cassée. Est-ce couvert ?"),
            (
                Author::Agent,
                "Hier",
                "Bonjour Piet, oui. Pouvez-vous nous envoyer une photo de l'étiquette intérieure, pour que nous expédiions la bonne taille ?",
            ),
        ],
    ),
    (
        7298,
        4,
        "Deuxième clé",
        Channel::Chat,
        Status::Waiting,
        [false, false, false],
        0,
        &[
            (Author::Customer, "Hier", "Puis-je avoir une deuxième clé pour mon conjoint ?"),
            (Author::Agent, "Hier", "Bien sûr. Elle coûte 15 € et arrive en 3 jours. Je la commande ?"),
        ],
    ),
    (
        7290,
        6,
        "Où faire l'entretien ?",
        Channel::Chat,
        Status::Solved,
        [false, true, false],
        0,
        &[
            (Author::Customer, "Jeudi", "Mon vélo demande un entretien. Où dois-je aller ?"),
            (Author::Agent, "Jeudi", "L'atelier de Gand a une place mardi à 9 h. Je vous l'ai réservée."),
            (Author::Customer, "Jeudi", "Parfait, merci !"),
        ],
    ),
];

/// Title and text put in the reply box.
const TEMPLATES: [(&str, &str); 3] = [
    (
        "Passage d'un mécanicien",
        "Un mécanicien peut passer aujourd'hui entre 14 h et 16 h avec une batterie neuve. Y a-t-il quelqu'un pour ouvrir la cour ?",
    ),
    (
        "Remboursement lancé",
        "Vous avez raison, nous vous avons débité deux fois. J'ai remboursé 79 € : ils arrivent sur votre compte sous 3 à 5 jours.",
    ),
    (
        "Suspension de l'abonnement",
        "Votre abonnement est suspendu. Déposez le vélo dans l'un de nos ateliers : nous vous le gardons.",
    ),
];

/// Requests received and solved, by hour of the day.
fn hours() -> Vec<ChartRow> {
    chart_rows! {
        hour, received, solved;
        "8:00", 9, 4;
        "9:00", 14, 11;
        "10:00", 11, 13;
        "11:00", 6, 9;
        "12:00", 4, 5;
        "13:00", 7, 6;
        "14:00", 8, 9;
    }
}

fn tickets() -> Vec<Ticket> {
    let ticket = |(id, customer, subject, channel, status, [urgent, mine, unread], waiting, replies): Row| {
        let reply = |(author, at, text): &(Author, &str, &str)| Reply {
            author: *author,
            at: at.to_string(),
            text: text.to_string(),
        };
        let replies = replies.iter().map(reply).collect();
        Ticket { id, customer, subject, channel, status, urgent, mine, unread, waiting, replies }
    };
    TICKETS.into_iter().map(ticket).collect()
}

fn wait(minutes: u32) -> String {
    match minutes {
        0 => String::new(),
        1..60 => format!("{minutes} min"),
        _ => format!("{} h {:02}", minutes / 60, minutes % 60),
    }
}

/// The queue and the open ticket, shared by the three panes.
#[derive(Clone, Copy)]
struct Desk {
    tickets: RwSignal<Vec<Ticket>>,
    opened: RwSignal<u32>,
    /// On a phone, the conversation covers the queue.
    reading: RwSignal<bool>,
}

impl Desk {
    fn ticket(self) -> Memo<Ticket> {
        Memo::new(move |_| {
            let (tickets, id) = (self.tickets.read(), self.opened.get());
            tickets.iter().find(|ticket| ticket.id == id).unwrap_or(&tickets[0]).clone()
        })
    }

    fn change(self, id: u32, change: impl FnOnce(&mut Ticket)) {
        self.tickets.update(|tickets| {
            if let Some(ticket) = tickets.iter_mut().find(|ticket| ticket.id == id) {
                change(ticket);
            }
        });
    }

    fn open(self, id: u32) {
        self.opened.set(id);
        self.reading.set(true);
        self.change(id, |ticket| ticket.unread = false);
    }
}

#[component]
fn Today() -> impl IntoView {
    const FIGURES: [(&str, &str); 3] =
        [("59", "demandes reçues"), ("57", "demandes résolues"), ("14 min", "avant une première réponse (médiane)")];
    let config = ChartConfig::new()
        .entry("received", ChartEntry::new("Reçues").theme("#b45309", "#d97706"))
        .entry("solved", ChartEntry::new("Résolue").theme("#78716c", "#a8a29e"));
    let figure = |(value, label): (&'static str, &'static str)| {
        view! {
            <p class="text-muted-foreground text-sm">
                <span class="text-foreground font-semibold tabular-nums">{value}</span>
                " "
                {label}
            </p>
        }
    };
    view! {
        <header class="flex h-14 shrink-0 items-center gap-x-6 border-b px-4">
            <h1 class="cn-font-heading flex items-center gap-2 text-base font-semibold">
                <Icon icon=lucide::BIKE_ICON class="size-5" />
                "Service client Pedalo"
            </h1>
            <div class="ms-auto hidden items-center gap-x-6 lg:flex">
                <span class="text-sm font-medium">"Aujourd'hui"</span>
                {FIGURES.map(figure).collect_view()}
            </div>
            <ChartContainer config=config class="ms-auto aspect-auto h-10 w-40 shrink-0 lg:ms-0">
                <BarChart data=hours() margin=ChartMargin::new(2.0, 0.0, 0.0, 0.0) bar_gap=1.0 bar_category_gap="22%">
                    <XAxis data_key="hour" hide=true />
                    <ChartTooltip>
                        <ChartTooltipContent />
                    </ChartTooltip>
                    <Bar data_key="received" fill="var(--color-received)" radius=[2, 2, 0, 0] />
                    <Bar data_key="solved" fill="var(--color-solved)" radius=[2, 2, 0, 0] />
                </BarChart>
            </ChartContainer>
        </header>
    }
}

#[component]
fn Queue(desk: Desk) -> impl IntoView {
    let view = RwSignal::new("mine".to_string());
    let search = RwSignal::new(String::new());
    let found = Memo::new(move |_| {
        let (view, search) = (view.read(), search.read().trim().to_lowercase());
        let keep = |ticket: &&Ticket| {
            let shown = match view.as_str() {
                "mine" => ticket.mine && ticket.status != Status::Solved,
                "new" => !ticket.mine && ticket.status != Status::Solved,
                _ => true,
            };
            let text = format!("{} {} {}", ticket.id, ticket.subject, CUSTOMERS[ticket.customer].name);
            shown && text.to_lowercase().contains(&search)
        };
        let mut found: Vec<Ticket> = desk.tickets.read().iter().filter(keep).cloned().collect();
        // Urgent first, then whoever has waited longest.
        found.sort_by_key(|ticket| (ticket.status != Status::Open, !ticket.urgent, u32::MAX - ticket.waiting));
        found
    });
    let row = move |ticket: Ticket| {
        let customer = &CUSTOMERS[ticket.customer];
        let last = ticket.replies.last().map(|reply| reply.text.clone()).unwrap_or_default();
        let id = ticket.id;
        let state = match ticket.status {
            Status::Open => wait(ticket.waiting),
            Status::Waiting => "Attente du client".to_string(),
            Status::Solved => "Résolue".to_string(),
        };
        let subject = if ticket.unread { "truncate text-sm font-semibold" } else { "truncate text-sm" };
        view! {
            <li>
                <button
                    type="button"
                    aria-current=move || (desk.opened.get() == id).then_some("true")
                    on:click=move |_| desk.open(id)
                    class="hover:bg-muted/50 aria-[current=true]:bg-muted focus-visible:ring-ring/50 block w-full px-4 py-3 text-start outline-none focus-visible:ring-3 focus-visible:ring-inset"
                >
                    <span class="flex items-center gap-2">
                        <span class="min-w-0 flex-1 truncate text-xs font-medium">{customer.name}</span>
                        {ticket
                            .urgent
                            .then(|| {
                                view! { <Badge variant=BadgeVariant::DestructiveLight size=BadgeSize::Xs>"Urgent"</Badge> }
                            })}
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{state}</span>
                    </span>
                    <span class="mt-1 flex items-center gap-2">
                        {ticket
                            .unread
                            .then(|| {
                                view! {
                                    <span class="bg-primary size-1.5 shrink-0 rounded-full">
                                        <span class="sr-only">"Non lue"</span>
                                    </span>
                                }
                            })}
                        <span class=subject>{ticket.subject}</span>
                    </span>
                    <span class="text-muted-foreground mt-0.5 block truncate text-xs">{last}</span>
                </button>
            </li>
        }
    };
    view! {
        <section aria-label="Demandes" class="flex h-full flex-col">
            <div class="space-y-3 border-b p-3">
                <InputGroup>
                    <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                        <Icon icon=lucide::SEARCH_ICON />
                    </InputGroupAddon>
                    <InputGroupInput
                        attr:r#type="search"
                        attr:aria-label="Chercher une demande"
                        attr:placeholder="Nom, sujet ou numéro"
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                </InputGroup>
                <Tabs value=view on_value_change=move |key| view.set(key)>
                    <TabsList class="w-full">
                        <TabsTrigger value="mine">"Les miennes"</TabsTrigger>
                        <TabsTrigger value="new">"Libres"</TabsTrigger>
                        <TabsTrigger value="all">"Toutes"</TabsTrigger>
                    </TabsList>
                </Tabs>
            </div>
            <ul class="min-h-0 flex-1 divide-y overflow-y-auto">
                {move || {
                    let found = found.get();
                    if found.is_empty() {
                        view! { <li class="text-muted-foreground p-6 text-center text-sm">"Aucune demande ici."</li> }.into_any()
                    } else {
                        found.into_iter().map(row).collect_view().into_any()
                    }
                }}
            </ul>
        </section>
    }
}

#[component]
fn ReplyRow(reply: Reply, customer: usize, id: String) -> impl IntoView {
    let person = &CUSTOMERS[customer];
    let ours = reply.author != Author::Customer;
    let (initials, name) = match reply.author {
        Author::Customer => (person.initials, person.name),
        _ => ("JD", "Joke Desmet"),
    };
    let (variant, label) = match reply.author {
        Author::Customer => (BubbleVariant::Muted, name.to_string()),
        Author::Agent => (BubbleVariant::Default, name.to_string()),
        Author::Note => (BubbleVariant::Outline, format!("{name}, note interne")),
    };
    view! {
        <MessageScrollerItem message_id=id>
            <Message align=if ours { MessageAlign::End } else { MessageAlign::Start }>
                <MessageAvatar class="size-8">
                    <Avatar>
                        <AvatarFallback>{initials}</AvatarFallback>
                    </Avatar>
                </MessageAvatar>
                <MessageContent>
                    <MessageHeader>
                        <span class="text-muted-foreground text-xs">{format!("{label}, {}", reply.at)}</span>
                    </MessageHeader>
                    <Bubble variant=variant align=if ours { BubbleAlign::End } else { BubbleAlign::Start }>
                        <BubbleContent>{reply.text}</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
        </MessageScrollerItem>
    }
}

#[component]
fn Composer(desk: Desk) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let note = RwSignal::new(false);
    // Each ticket starts with an empty box.
    Effect::watch(move || desk.opened.get(), move |_, _, _| text.set(String::new()), false);
    let empty = Signal::derive(move || text.read().trim().is_empty());
    let send = move || {
        if empty.get_untracked() {
            return;
        }
        let written = text.get_untracked().trim().to_string();
        let author = if note.get_untracked() { Author::Note } else { Author::Agent };
        desk.change(desk.opened.get_untracked(), |ticket| {
            ticket.replies.push(Reply { author, at: "À l'instant".to_string(), text: written });
            ticket.mine = true;
            if author == Author::Agent {
                ticket.status = Status::Waiting;
                ticket.waiting = 0;
            }
        });
        text.set(String::new());
    };
    let shortcut = move |ev: KeyboardEvent| {
        if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) {
            ev.prevent_default();
            send();
        }
    };
    let template = move |(title, body): (&'static str, &'static str)| {
        view! { <DropdownMenuItem on:click=move |_| text.set(body.to_string())>{title}</DropdownMenuItem> }
    };
    let placeholder = move || if note.get() { "Note pour l'équipe" } else { "Répondre au client" };
    view! {
        <div class="shrink-0 border-t p-3">
            <InputGroup class=Signal::derive(move || if note.get() { "bg-warning/10" } else { "" }.to_string())>
                <InputGroupTextarea
                    class="max-h-40 min-h-18"
                    attr:aria-label=placeholder
                    attr:placeholder=placeholder
                    prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))
                    on:keydown=shortcut
                />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd class="flex-wrap">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Sm)>
                            <Icon icon=lucide::NOTEBOOK_TEXT_ICON />
                            "Réponses types"
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start class="w-56">
                            {TEMPLATES.map(template).collect_view()}
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <Label html_for="support-note" class="flex items-center gap-2 text-xs font-normal">
                        <Switch
                            id="support-note"
                            size=SwitchSize::Sm
                            checked=note
                            on_checked_change=move |on| note.set(on)
                        />
                        "Note interne"
                    </Label>
                    <InputGroupButton
                        variant=ButtonVariant::Default
                        size=InputGroupButtonSize::Sm
                        class="ms-auto"
                        on:click=move |_| send()
                    >
                        {move || if note.get() { "Noter" } else { "Envoyer" }}
                        <Kbd class="max-sm:hidden">"Ctrl ↵"</Kbd>
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}

#[component]
fn Conversation(desk: Desk) -> impl IntoView {
    let ticket = desk.ticket();
    let solved = Memo::new(move |_| ticket.read().status == Status::Solved);
    let solve = move |_| {
        let (id, before) = (desk.opened.get_untracked(), ticket.get_untracked());
        if solved.get_untracked() {
            desk.change(id, |ticket| ticket.status = Status::Open);
            return;
        }
        desk.change(id, |ticket| ticket.status = Status::Solved);
        toast::success(format!("Demande {id} résolue"))
            .action("Annuler", move |_| desk.change(id, |ticket| ticket.status = before.status))
            .show();
    };
    let replies = move || {
        let ticket = ticket.get();
        let replies = ticket.replies.into_iter().enumerate();
        replies.map(|(index, reply)| (format!("{}-{index}", ticket.id), ticket.customer, reply)).collect::<Vec<_>>()
    };
    view! {
        <section aria-label="Conversation" class="flex h-full min-w-0 flex-col">
            <div class="flex shrink-0 items-center gap-3 border-b px-4 py-3">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="md:hidden"
                    attr:aria-label="Revenir aux demandes"
                    on:click=move |_| desk.reading.set(false)
                >
                    <Icon icon=lucide::ARROW_LEFT_ICON />
                </Button>
                <div class="min-w-0 flex-1">
                    <h2 class="truncate text-sm font-semibold">{move || ticket.read().subject}</h2>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <Icon icon=Signal::derive(move || ticket.read().channel.icon()) class="size-3.5" />
                        {move || format!("{}, demande {}", ticket.read().channel.label(), ticket.read().id)}
                    </p>
                </div>
                <div class="lg:hidden">
                    <Sheet>
                        <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm)
                            .attr("aria-label", "Fiche du client")>
                            <Icon icon=lucide::USER_ICON />
                        </SheetTrigger>
                        <SheetContent>
                            <SheetHeader class="sr-only">
                                <SheetTitle>"Client"</SheetTitle>
                            </SheetHeader>
                            <Details desk=desk />
                        </SheetContent>
                    </Sheet>
                </div>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=solve>
                    <Icon icon=Signal::derive(move || {
                        if solved.get() { lucide::ROTATE_CCW_ICON } else { lucide::CHECK_ICON }
                    }) />
                    {move || if solved.get() { "Rouvrir" } else { "Résoudre" }}
                </Button>
            </div>
            <MessageScrollerProvider auto_scroll=true>
                <MessageScroller class="min-h-0 flex-1">
                    <MessageScrollerViewport label="Messages">
                        <MessageScrollerContent class="gap-6 p-4 lg:p-6">
                            <For each=replies key=|(id, ..)| id.clone() let((id, customer, reply))>
                                <ReplyRow reply=reply customer=customer id=id />
                            </For>
                        </MessageScrollerContent>
                    </MessageScrollerViewport>
                    <MessageScrollerButton />
                </MessageScroller>
            </MessageScrollerProvider>
            <Composer desk=desk />
        </section>
    }
}

#[component]
fn Details(desk: Desk) -> impl IntoView {
    let ticket = desk.ticket();
    let customer = Signal::derive(move || ticket.read().customer);
    let facts = move || {
        let customer = &CUSTOMERS[customer.get()];
        let fact = |(label, value): (&'static str, &'static str)| {
            view! {
                <div class="flex gap-3 text-sm">
                    <dt class="text-muted-foreground w-24 shrink-0">{label}</dt>
                    <dd class="min-w-0">{value}</dd>
                </div>
            }
        };
        let facts = [
            ("Abonnement", customer.plan),
            ("Vélo", customer.bike),
            ("Ville", customer.city),
            ("Depuis", customer.since),
        ];
        facts.map(fact).collect_view()
    };
    let history = move || {
        let history = CUSTOMERS[customer.get()].history;
        if history.is_empty() {
            return view! { <p class="text-muted-foreground text-sm">"C'est sa première demande."</p> }.into_any();
        }
        let row = |(subject, date): &(&'static str, &'static str)| {
            view! {
                <li class="flex justify-between gap-3 text-sm">
                    <span class="min-w-0 truncate">{*subject}</span>
                    <span class="text-muted-foreground shrink-0">{*date}</span>
                </li>
            }
        };
        view! { <ul class="space-y-2">{history.iter().map(row).collect_view()}</ul> }.into_any()
    };
    let urgent = Signal::derive(move || ticket.read().urgent);
    let assigned = Signal::derive(move || if ticket.read().mine { "me" } else { "none" }.to_string());
    let assign = move |to: String| desk.change(desk.opened.get_untracked(), |ticket| ticket.mine = to == "me");
    let people = vec![("none", "Personne"), ("me", "Joke Desmet (vous)")];
    let choices = people.clone();
    let choice = |(value, label): (&'static str, &'static str)| view! { <SelectItem value=value>{label}</SelectItem> };
    view! {
        <aside aria-label="Client" class="h-full space-y-6 overflow-y-auto p-4 lg:p-5">
            <div class="flex items-center gap-3">
                <Avatar size=AvatarSize::Lg>
                    <AvatarFallback>{move || CUSTOMERS[customer.get()].initials}</AvatarFallback>
                </Avatar>
                <p class="min-w-0 truncate font-medium">{move || CUSTOMERS[customer.get()].name}</p>
            </div>
            <dl class="space-y-2">{facts}</dl>
            <Separator />
            <FieldGroup class="gap-4">
                <Field>
                    <FieldLabel html_for="support-assigned">"Confiée à"</FieldLabel>
                    <Select items=people value=assigned on_value_change=assign>
                        <SelectTrigger id="support-assigned" class="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{choices.iter().copied().map(choice).collect_view()}</SelectContent>
                    </Select>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldLabel html_for="support-urgent">"Urgente, passe en tête de file"</FieldLabel>
                    <Switch
                        id="support-urgent"
                        checked=urgent
                        on_checked_change=move |on| {
                            desk.change(desk.opened.get_untracked(), |ticket| ticket.urgent = on);
                        }
                    />
                </Field>
            </FieldGroup>
            <Separator />
            <div class="space-y-2.5">
                <h3 class="text-sm font-medium">"Demandes précédentes"</h3>
                {history}
            </div>
        </aside>
    }
}

#[component]
pub fn Support() -> impl IntoView {
    let desk = Desk { tickets: RwSignal::new(tickets()), opened: RwSignal::new(7312), reading: RwSignal::new(false) };
    let is_mobile = use_is_mobile();
    let panes = move || {
        if is_mobile.get() {
            return view! {
                <div class="min-h-0 flex-1">
                    {move || {
                        if desk.reading.get() {
                            view! { <Conversation desk=desk /> }.into_any()
                        } else {
                            view! { <Queue desk=desk /> }.into_any()
                        }
                    }}
                </div>
            }
            .into_any();
        }
        view! {
            <ResizablePanelGroup orientation=Orientation::Horizontal class="min-h-0 flex-1">
                <ResizablePanel id="queue" default_size="26%" min_size=250.0>
                    <Queue desk=desk />
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel id="conversation" default_size="50%" min_size=340.0>
                    <Conversation desk=desk />
                </ResizablePanel>
                <ResizableHandle class="max-lg:hidden" />
                <ResizablePanel id="customer" default_size="24%" min_size=250.0 class="max-lg:hidden">
                    <Details desk=desk />
                </ResizablePanel>
            </ResizablePanelGroup>
        }
        .into_any()
    };
    view! {
        <div class="bg-background flex h-svh flex-col">
            <Today />
            {panes}
        </div>
        <Toaster position=ToastPosition::TopCenter />
    }
}
