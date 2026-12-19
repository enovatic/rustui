// Deplacement des elements, a la souris et au clavier, avec le trait d'insertion.
import { useState } from "react"
import { createOnDropHandler, dragAndDropFeature, hotkeysCoreFeature, keyboardDragAndDropFeature, selectionFeature, syncDataLoaderFeature } from "@headless-tree/core"
import { useTree } from "@headless-tree/react"
import { Tree, TreeDragLine, TreeItem, TreeItemLabel } from "@/registry-reui/bases/base/reui/tree"

type Item = { name: string; children?: string[] }

const items = (): Record<string, Item> => ({
  root: { name: "Root", children: ["sales", "support", "archive", "notes"] },
  sales: { name: "Sales", children: ["leads", "accounts"] },
  leads: { name: "Leads" },
  accounts: { name: "Accounts", children: ["acme", "globex"] },
  acme: { name: "Acme" },
  globex: { name: "Globex" },
  support: { name: "Support", children: ["open", "closed"] },
  open: { name: "Open tickets" },
  closed: { name: "Closed tickets" },
  archive: { name: "Archive", children: [] },
  notes: { name: "Notes" },
})

export function Movable({ reorder, selection }: { reorder: boolean; selection: boolean }) {
  const [data] = useState(items)
  const tree = useTree<Item>({
    initialState: { expandedItems: ["sales", "accounts"] },
    indent: 20,
    rootItemId: "root",
    canReorder: reorder,
    getItemName: (item) => item.getItemData().name,
    isItemFolder: (item) => item.getItemData().children !== undefined,
    dataLoader: { getItem: (id) => data[id], getChildren: (id) => data[id].children ?? [] },
    onDrop: createOnDropHandler((item, children) => {
      data[item.getId()].children = children
    }),
    features: [syncDataLoaderFeature, ...(selection ? [selectionFeature] : []), hotkeysCoreFeature, dragAndDropFeature, keyboardDragAndDropFeature],
  })
  return (
    <div className="mx-auto w-80 p-4">
      <Tree indent={20} tree={tree}>
        {tree.getItems().map((item) => (
          <TreeItem key={item.getId()} item={item}>
            <TreeItemLabel />
          </TreeItem>
        ))}
        <TreeDragLine />
      </Tree>
    </div>
  )
}

export default function Pattern() {
  return <Movable reorder selection />
}
