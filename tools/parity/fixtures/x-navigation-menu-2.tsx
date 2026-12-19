// Menu vertical, ouvert des le depart, centre sous son declencheur.
import {
  NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
} from "@/registry/bases/base/ui/navigation-menu"

export default function Pattern() {
  return (
    <div className="flex items-center justify-center">
      <NavigationMenu orientation="vertical" defaultValue="two" align="center">
        <NavigationMenuList className="flex-col">
          <NavigationMenuItem value="one">
            <NavigationMenuTrigger>Getting started</NavigationMenuTrigger>
            <NavigationMenuContent>
              <ul className="w-80">
                <li><NavigationMenuLink render={<a href="#" />}>Introduction</NavigationMenuLink></li>
              </ul>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem value="two">
            <NavigationMenuTrigger>Status</NavigationMenuTrigger>
            <NavigationMenuContent>
              <ul className="grid w-[200px] gap-2">
                <li><NavigationMenuLink render={<a href="#" />}>Backlog</NavigationMenuLink></li>
                <li><NavigationMenuLink render={<a href="#" />}>Done</NavigationMenuLink></li>
              </ul>
            </NavigationMenuContent>
          </NavigationMenuItem>
          <NavigationMenuItem value="three">
            <NavigationMenuTrigger disabled>Components</NavigationMenuTrigger>
          </NavigationMenuItem>
        </NavigationMenuList>
      </NavigationMenu>
    </div>
  )
}
