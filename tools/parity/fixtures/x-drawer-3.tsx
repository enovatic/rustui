// Tiroir du haut, a paliers, dont l'appelant refuse la fermeture.
import * as React from "react"
import { Button } from "@/registry/bases/base/ui/button"
import { Drawer, DrawerContent, DrawerDescription, DrawerHeader, DrawerTitle, DrawerTrigger } from "@/registry/bases/base/ui/drawer"

export default function Pattern() {
  const [open, setOpen] = React.useState(false)
  return (
    <div className="flex items-center justify-center gap-2">
      <Drawer showSwipeHandle swipeDirection="up" open={open} onOpenChange={(next) => next && setOpen(true)} snapPoints={[0.3, 1]} defaultSnapPoint={1} disablePointerDismissal>
        <DrawerTrigger render={<Button variant="outline">Open</Button>} />
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>Locked</DrawerTitle>
            <DrawerDescription>Nothing closes this one.</DrawerDescription>
          </DrawerHeader>
        </DrawerContent>
      </Drawer>
    </div>
  )
}
