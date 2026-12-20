use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCard11() -> impl IntoView {
    view! {
        <div class="relative size-fit">
            <Card class="relative z-1 w-full max-w-xs">
                <CardHeader>
                    <CardTitle>"Default Card"</CardTitle>
                    <CardDescription>"This card uses the default size variant."</CardDescription>
                </CardHeader>
                <CardContent>
                    <p>
                        r#"The card component supports a size prop that defaults to "default" for standard spacing and sizing."#
                    </p>
                </CardContent>
                <CardFooter>
                    <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
                </CardFooter>
            </Card>
            <div class="bg-card rounded-lg absolute inset-4 -bottom-3 z-0 border shadow-md shadow-black/1" />
            <div class="bg-card rounded-lg absolute inset-2 -bottom-1.5 z-0 border shadow-md shadow-black/1" />
        </div>
    }
}
