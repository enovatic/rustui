use leptos::prelude::*;
use rustui::*;

const CODE: &str = r#"export async function resolveWorkspaceMembershipForActiveSubscription(workspaceId: string, userId: string) {
  const membership = await db.membership.findFirst({ where: { workspaceId, userId, status: "active" } })
  if (!membership) throw new WorkspaceAccessError("No active membership for this workspace")
  return membership
}

export function formatSeatSummary(seats: number, used: number) {
  return `${used} of ${seats} seats in use, ${Math.max(0, seats - used)} remaining`
}

export function countBillableSeats(members: Member[]) {
  return members.filter((member) => member.status === "active" && !member.isGuest).length
}

export function canInviteMember(seats: number, used: number) {
  return used < seats
}"#;

#[component]
pub fn CCodeBlock2() -> impl IntoView {
    // Le bouton se pose sur le code, qui défile dessous : il lui faut son propre fond.
    view! {
        <CodeBlock code=CODE language="typescript" class="w-full max-w-2xl">
            <CodeBlockCopyButton
                variant=ButtonVariant::Outline
                size=ButtonSize::IconSm
                class="bg-card hover:bg-muted"
            />
            // La limite de hauteur se pose sur la vue, pas sur la zone : une zone bornée couperait le code sans défiler.
            <ScrollArea class="rounded-[inherit] **:data-[slot=scroll-area-viewport]:max-h-56">
                <CodeBlockContent />
                <ScrollBar orientation=Orientation::Horizontal />
            </ScrollArea>
        </CodeBlock>
    }
}
