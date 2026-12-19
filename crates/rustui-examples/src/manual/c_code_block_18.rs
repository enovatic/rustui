use leptos::prelude::*;
use rustui::*;

const PATCH: &str = r#"diff --git a/lib/seats.ts b/lib/seats.ts
--- a/lib/seats.ts
+++ b/lib/seats.ts
@@ -12,7 +12,8 @@ export async function countBillableSeats(workspaceId: string) {
   const members = await db.member.findMany({ where: { workspaceId } })
-  const used = members.length
+  const used = members.filter((member) => !member.isGuest).length
+  if (used < 0) throw new SeatCountError(workspaceId)
   return { used, total: await seatAllowance(workspaceId) }
 }
diff --git a/app/api/invites/route.ts b/app/api/invites/route.ts
--- a/app/api/invites/route.ts
+++ b/app/api/invites/route.ts
@@ -3,6 +3,7 @@ export async function POST(request: Request) {
   const { email } = await request.json()
+  if (!email) return new Response("email required", { status: 422 })
   const invite = await createInvite(session.workspaceId, email)
   return Response.json(invite, { status: 201 })
 }"#;

#[component]
pub fn CCodeBlock18() -> impl IntoView {
    // Couleurs, signes et doubles numéros viennent tous de la lecture du diff.
    let file = |file: CodeBlockPatchFile| {
        let name = file.file.rsplit('/').next().unwrap_or_default();
        let filename = format!("{name}.patch");
        let label = format!("Patch for {}", file.file);
        view! {
            <CodeBlock lines=file.lines show_line_numbers=true label=label>
                <CodeBlockHeader>
                    <CodeBlockTitle>{file.file}</CodeBlockTitle>
                    <div class="ml-auto flex items-center gap-1.5">
                        <Badge variant=BadgeVariant::SuccessLight>"+" {file.added}</Badge>
                        <Badge variant=BadgeVariant::DestructiveLight>"-" {file.removed}</Badge>
                        <CodeBlockDownloadButton filename=filename />
                    </div>
                </CodeBlockHeader>
            </CodeBlock>
        }
    };
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-3">
            {parse_unified_diff(PATCH).into_iter().map(file).collect_view()}
        </div>
    }
}
