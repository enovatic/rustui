use leptos::prelude::*;
use rustui::*;

struct File {
    name: &'static str,
    added: u32,
    removed: u32,
    code: &'static str,
}

const FILES: [File; 3] = [
    File {
        name: "app/api/invites/route.ts",
        added: 12,
        removed: 3,
        code: "export async function POST(request: Request) {
  const { email } = await request.json()
  const invite = await createInvite(session.workspaceId, email)
  return Response.json(invite, { status: 201 })
}",
    },
    File {
        name: "lib/seats.ts",
        added: 8,
        removed: 0,
        code: "export async function countBillableSeats(workspaceId: string) {
  const members = await db.member.findMany({ where: { workspaceId } })
  const used = members.filter((member) => !member.isGuest).length
  return { used, total: await seatAllowance(workspaceId) }
}",
    },
    File {
        name: "emails/workspace-invite.tsx",
        added: 24,
        removed: 1,
        code: "export function WorkspaceInvite({ workspace }: InviteProps) {
  return (
    <Email preview={`Join ${workspace.name}`}>
      <Button href={workspace.inviteUrl}>Accept invite</Button>
    </Email>
  )
}",
    },
];

#[component]
pub fn CCodeBlock26() -> impl IntoView {
    let file = |File { name, added, removed, code }: File| {
        view! {
            <CodeBlock code=code language="tsx" show_line_numbers=true>
                <CodeBlockHeader class="gap-2">
                    <CodeBlockTitle>{name}</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">
                        <Badge variant=BadgeVariant::SuccessLight>"+" {added}</Badge>
                        <Badge variant=BadgeVariant::DestructiveLight>"-" {removed}</Badge>
                        <CodeBlockCopyButton />
                    </div>
                </CodeBlockHeader>
            </CodeBlock>
        }
    };
    view! {
        <Card class="w-full max-w-2xl gap-0 py-0">
            <CardContent class="p-0">
                <ScrollArea class="h-96 rounded-[inherit]">
                    <div class="flex flex-col gap-3 p-3">{FILES.map(file).collect_view()}</div>
                </ScrollArea>
            </CardContent>
        </Card>
    }
}
