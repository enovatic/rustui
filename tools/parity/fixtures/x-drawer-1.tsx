// Tiroir a paliers, avec poignee : chaque geste choisit un palier ou referme.
import { Button } from "@/registry/bases/base/ui/button"
import { Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger } from "@/registry/bases/base/ui/drawer"

export default function Pattern() {
  return (
    <div className="flex items-center justify-center gap-2">
      {[false, true].map((sequential) => (
        <Drawer key={String(sequential)} showSwipeHandle snapPoints={["148px", 0.5, 1]} snapToSequentialPoints={sequential}>
          <DrawerTrigger render={<Button variant="outline">Open</Button>} />
          <DrawerContent>
            <DrawerHeader>
              <DrawerTitle>Invoices</DrawerTitle>
              <DrawerDescription>Three invoices are waiting.</DrawerDescription>
            </DrawerHeader>
            <DrawerFooter>
              <DrawerClose render={<Button>Done</Button>} />
            </DrawerFooter>
          </DrawerContent>
        </Drawer>
      ))}
    </div>
  )
}
