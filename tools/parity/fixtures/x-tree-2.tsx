// On pose seulement sur un element, et rien ne se selectionne.
import { Movable } from "./x-tree-1"

export default function Pattern() {
  return <Movable reorder={false} selection={false} />
}
