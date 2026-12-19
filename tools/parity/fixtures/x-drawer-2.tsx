// Tiroirs empiles, puis tiroir non modal attache a droite.
import { Button } from "@/registry/bases/base/ui/button"
import { Drawer, DrawerContent, DrawerDescription, DrawerHeader, DrawerTitle, DrawerTrigger } from "@/registry/bases/base/ui/drawer"

export default function Pattern() {
  return (
    <div className="flex items-center justify-center gap-2">
      <Drawer showSwipeHandle>
        <DrawerTrigger render={<Button variant="outline">Account</Button>} />
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>Account</DrawerTitle>
            <DrawerDescription>Sign-in and billing.</DrawerDescription>
          </DrawerHeader>
          <div className="h-60 p-4">
            <Drawer showSwipeHandle>
              <DrawerTrigger render={<Button>Billing</Button>} />
              <DrawerContent>
                <DrawerHeader>
                  <DrawerTitle>Billing</DrawerTitle>
                  <DrawerDescription>Paid by card.</DrawerDescription>
                </DrawerHeader>
                <div className="h-40 p-4"><Button>Change card</Button></div>
              </DrawerContent>
            </Drawer>
          </div>
        </DrawerContent>
      </Drawer>
      <Drawer showSwipeHandle modal={false} swipeDirection="right">
        <DrawerTrigger render={<Button variant="outline">Filters</Button>} />
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>Filters</DrawerTitle>
            <DrawerDescription>Two filters are active.</DrawerDescription>
          </DrawerHeader>
        </DrawerContent>
      </Drawer>
    </div>
  )
}
