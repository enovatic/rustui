use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconStack5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="max-w-md py-10">
                <EmptyHeader>
                    <EmptyMedia>
                        <IconStack attr:aria-hidden="true" class="text-primary h-24 w-22">
                            <Icon icon=lucide::INBOX_ICON class="text-primary size-5" />
                        </IconStack>
                    </EmptyMedia>
                    <EmptyTitle>"Workspace is ready"</EmptyTitle>
                    <EmptyDescription>
                        "Invite teammates or connect a data source to start filling this view."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent class="flex-row justify-center gap-2">
                    <Button size=ButtonSize::Sm>
                        <Icon icon=lucide::USER_PLUS_ICON attr:data-icon="inline-start" />
                        "Invite team"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                        <Icon icon=lucide::DATABASE_ICON attr:data-icon="inline-start" />
                        "Connect source"
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
