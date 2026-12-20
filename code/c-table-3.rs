use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTable3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col">
            <Card class="p-0">
                <CardContent class="p-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>"Task"</TableHead>
                                <TableHead class="text-right">"Status"</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            <TableRow>
                                <TableCell class="font-medium">"Design homepage"</TableCell>
                                <TableCell class="text-right">
                                    <span class="inline-flex items-center rounded-full px-2 py-1 text-xs font-medium bg-green-500/10 text-green-700">
                                        "Completed"
                                    </span>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Implement API"</TableCell>
                                <TableCell class="text-right">
                                    <span class="inline-flex items-center rounded-full px-2 py-1 text-xs font-medium bg-yellow-500/10 text-yellow-700">
                                        "In Progress"
                                    </span>
                                </TableCell>
                            </TableRow>
                            <TableRow>
                                <TableCell class="font-medium">"Write tests"</TableCell>
                                <TableCell class="text-right">
                                    <span class="inline-flex items-center rounded-full px-2 py-1 text-xs font-medium bg-gray-500/10 text-gray-700">
                                        "Pending"
                                    </span>
                                </TableCell>
                            </TableRow>
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    }
}
