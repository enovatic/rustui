use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTable2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>"Invoice"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-right">"Amount"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell class="font-medium">"INV001"</TableCell>
                        <TableCell>"Paid"</TableCell>
                        <TableCell class="text-right">"$250.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-medium">"INV002"</TableCell>
                        <TableCell>"Pending"</TableCell>
                        <TableCell class="text-right">"$150.00"</TableCell>
                    </TableRow>
                    <TableRow>
                        <TableCell class="font-medium">"INV003"</TableCell>
                        <TableCell>"Unpaid"</TableCell>
                        <TableCell class="text-right">"$350.00"</TableCell>
                    </TableRow>
                </TableBody>
                <TableFooter>
                    <TableRow>
                        <TableCell attr:colspan="2">"Total"</TableCell>
                        <TableCell class="text-right font-bold">"$750.00"</TableCell>
                    </TableRow>
                </TableFooter>
            </Table>
        </div>
    }
}
