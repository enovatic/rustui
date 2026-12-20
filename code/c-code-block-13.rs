use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const CODE: &str = r#"export async function createInvite(workspaceId: string, email: string) {
  const workspace = await db.workspace.findUnique({ where: { id: workspaceId } })
  if (!workspace) throw new WorkspaceNotFoundError(workspaceId)

  const seats = await countBillableSeats(workspaceId)
  if (seats.used >= seats.total) {
    throw new SeatLimitError(workspaceId, seats.total)
  }

  const invite = await db.invite.create({
    data: { workspaceId, email, status: "pending" },
  })

  await mail.send({ to: email, template: "workspace-invite" })
  return invite
}"#;

/// Compte les mots trouvés dans le code du bloc qui l'entoure, en respectant les majuscules comme la mise en évidence.
#[component]
fn MatchCount(query: RwSignal<String>) -> impl IntoView {
    let source = use_code_block_config().code;
    let matches = Memo::new(move |_| {
        let query = query.read();
        let needle = query.trim();
        (needle.len() >= 2).then(|| source.read().matches(needle).count())
    });
    move || {
        let count = matches.get()?;
        let variant = if count > 0 { BadgeVariant::PrimaryLight } else { BadgeVariant::Secondary };
        Some(view! { <Badge variant=variant>{count} " " {if count == 1 { "match" } else { "matches" }}</Badge> })
    }
}

#[component]
pub fn CCodeBlock13() -> impl IntoView {
    let query = RwSignal::new("workspace".to_string());
    // Une seule lettre marquerait presque toutes les lignes.
    let words = Signal::derive(move || {
        let query = query.read();
        let needle = query.trim();
        if needle.len() < 2 { Vec::new() } else { vec![CodeBlockWordSpec::from(needle)] }
    });
    view! {
        <CodeBlock
            code=CODE
            language="typescript"
            show_line_numbers=true
            highlighted_words=words
            class="w-full max-w-2xl"
        >
            <CodeBlockHeader class="gap-2">
                <CodeBlockTitle>"invites.ts"</CodeBlockTitle>
                <div class="ml-auto flex items-center gap-2">
                    <MatchCount query=query />
                    <ButtonGroup>
                        <Input
                            r#type="search"
                            attr:aria-label="Search in file"
                            attr:placeholder="Search"
                            attr:value=move || query.get()
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                            class="w-40 text-xs"
                        />
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Icon
                            attr:aria-label="Clear search"
                            disabled=Signal::derive(move || query.read().is_empty())
                            on:click=move |_| query.set(String::new())
                        >
                            <Icon icon=lucide::XICON />
                        </Button>
                    </ButtonGroup>
                </div>
            </CodeBlockHeader>
            <CodeBlockCopyButton
                variant=ButtonVariant::Outline
                size=ButtonSize::IconXs
                class="bg-card hover:bg-muted"
            />
            <ScrollArea class="rounded-[inherit] **:data-[slot=scroll-area-viewport]:max-h-72">
                <CodeBlockContent />
                <ScrollBar orientation=Orientation::Horizontal />
            </ScrollArea>
        </CodeBlock>
    }
}
