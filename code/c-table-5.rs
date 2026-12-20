use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTable5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Card class="p-0">
                <CardContent class="p-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Item"</TableHead>
                                <TableHead>"Quantity"</TableHead>
                                <TableHead class="text-right">"Price"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="font-medium">"Item Alpha"</TableCell>
                                <TableCell>
                                    <Input r#type="number" attr:value="1" class="h-8 w-20" attr:min="0" />
                                </TableCell>
                                <TableCell class="text-right">"$10.00"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Item Beta"</TableCell>
                                <TableCell>
                                    <Input r#type="number" attr:value="2" class="h-8 w-20" attr:min="0" />
                                </TableCell>
                                <TableCell class="text-right">"$20.00"</TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Item Gamma"</TableCell>
                                <TableCell>
                                    <Input r#type="number" attr:value="1" class="h-8 w-20" attr:min="0" />
                                </TableCell>
                                <TableCell class="text-right">"$30.00"</TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}
