use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Card class="w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Recent Documents"</CardTitle>
                    <CardDescription>"A list of your recently opened documents."</CardDescription>
                </CardHeader>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant=EmptyMediaVariant::Icon>
                                <Icon icon=lucide::FILE_ICON />
                            </EmptyMedia>
                            <EmptyTitle>"No documents yet"</EmptyTitle>
                            <EmptyDescription>"You haven't opened any documents recently."</EmptyDescription>
                        </EmptyHeader>
                        <EmptyContent>
                            <Button size=ButtonSize::Sm>"Create Document"</Button>
                        </EmptyContent>
                    </Empty>
                </CardContent>
            </Card>
        </div>
    }
}
