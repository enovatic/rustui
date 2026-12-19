// Plusieurs menus cote a cote : aucun exemple d'origine n'en ouvre un second depuis le premier.
import { Button } from "@/registry/bases/base/ui/button"
import {
  NavigationMenu, NavigationMenuContent, NavigationMenuIndicator, NavigationMenuItem, NavigationMenuLink, NavigationMenuList,
  NavigationMenuTrigger, navigationMenuTriggerStyle,
} from "@/registry/bases/base/ui/navigation-menu"

export default function Pattern() {
  return (
    <div className="flex items-center justify-center">
      <Button>Before</Button>
      <NavigationMenu>
        <NavigationMenuList>
          <NavigationMenuItem>
            <NavigationMenuTrigger>Getting started</NavigationMenuTrigger>
            <NavigationMenuContent>
              <ul className="w-80">
                <li><NavigationMenuLink render={<a href="#" />}>Introduction</NavigationMenuLink></li>
                <li><NavigationMenuLink render={<a href="#" />} active closeOnClick>Installation</NavigationMenuLink></li>
              </ul>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem>
            <NavigationMenuTrigger>Components</NavigationMenuTrigger>
            <NavigationMenuContent>
              <div className="w-[500px]">
                <ul className="grid grid-cols-2 gap-1">
                  <li><NavigationMenuLink render={<a href="#" />}>Dialog</NavigationMenuLink></li>
                  <li><NavigationMenuLink render={<a href="#" />}>Popover</NavigationMenuLink></li>
                  <li><NavigationMenuLink render={<a href="#" />}>Select</NavigationMenuLink></li>
                  <li><NavigationMenuLink render={<a href="#" />}>Tooltip</NavigationMenuLink></li>
                </ul>
                <Button className="w-full">Learn more</Button>
              </div>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem>
            <NavigationMenuLink render={<a href="#" />} className={navigationMenuTriggerStyle()}>Documentation</NavigationMenuLink>
          </NavigationMenuItem>
          <NavigationMenuItem value="status">
            <NavigationMenuTrigger>Status</NavigationMenuTrigger>
            <NavigationMenuContent>
              <ul className="grid w-[200px] gap-2">
                <li><NavigationMenuLink render={<a href="#" />}>Backlog</NavigationMenuLink></li>
              </ul>
            </NavigationMenuContent>
            <NavigationMenuIndicator />
          </NavigationMenuItem>
        </NavigationMenuList>
      </NavigationMenu>
      <Button>After</Button>
    </div>
  )
}
