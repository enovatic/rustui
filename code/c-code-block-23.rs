use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export async function syncWorkspace(workspaceId: string) {
  const workspace = await db.workspace.findUnique({ where: { id: workspaceId } })

  if (!workspace) {
    throw new WorkspaceNotFoundError(workspaceId)
  }

  const members = await db.member.findMany({ where: { workspaceId } })

  for (const member of members) {
    if (member.status === "invited") {
      await mail.send({
        to: member.email,
        template: "workspace-reminder",
      })
    }
  }

  return { synced: members.length }
}"#;

/// Première ligne de chaque partie repliable.
const REGION_STARTS: [usize; 5] = [1, 4, 10, 11, 12];

#[component]
pub fn CCodeBlock23() -> impl IntoView {
    // La branche intérieure est repliée au départ : replier la ligne 10 puis la rouvrir la retrouve repliée.
    let folded = RwSignal::new(vec![11]);
    view! {
        <CodeBlock
            code=CODE
            language="typescript"
            show_line_numbers=true
            class="w-full max-w-2xl"
            foldable=true
            folded=folded
            on_folded_change=move |next| folded.set(next)
        >
            <CodeBlockHeader class="gap-1.5">
                <CodeBlockTitle>"sync-workspace.ts"</CodeBlockTitle>
                <div class="ml-auto flex items-center gap-1">
                    <Button
                        size=ButtonSize::Xs
                        variant=ButtonVariant::Ghost
                        on:click=move |_| folded.set(REGION_STARTS.to_vec())
                    >
                        "Fold all"
                    </Button>
                    <Button
                        size=ButtonSize::Xs
                        variant=ButtonVariant::Ghost
                        disabled=Signal::derive(move || folded.read().is_empty())
                        on:click=move |_| folded.set(Vec::new())
                    >
                        "Unfold all"
                    </Button>
                    <Separator orientation=Orientation::Vertical class="h-4" />
                    <CodeBlockCopyButton />
                </div>
            </CodeBlockHeader>
            <ScrollArea class="rounded-[inherit] **:data-[slot=scroll-area-viewport]:max-h-72">
                <CodeBlockContent />
                <ScrollBar orientation=Orientation::Horizontal />
            </ScrollArea>
        </CodeBlock>
    }
}
