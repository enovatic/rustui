use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCard1() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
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
    }
}
