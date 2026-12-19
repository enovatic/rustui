// Une etiquette par choix, avec le chemin quand deux libelles se confondent.
import { Cascader, CascaderChips, CascaderContent, CascaderEmpty, CascaderList, CascaderPanel, CascaderStatus, useCascaderAnchor } from "@/registry-reui/bases/base/reui/cascader/cascader"
import { CascaderItems } from "@/registry-reui/bases/base/reui/cascader/cascader-item"
import { CascaderBreadcrumb, CascaderInput, CascaderNav } from "@/registry-reui/bases/base/reui/cascader/cascader-nav"

const items = [
  { value: "name", label: "Name" },
  { value: "address", label: "Address", children: [{ value: "address.city", label: "City" }, { value: "address.country", label: "Country" }] },
  { value: "billing", label: "Billing", children: [{ value: "billing.zip", label: "Postcode" }, { value: "billing.country", label: "Country" }] },
]

export default function Pattern() {
  const anchor = useCascaderAnchor()
  return (
    <div className="mx-auto w-full max-w-sm p-4">
      <Cascader items={items} multiple defaultValue={["address.country", "name", "billing.country", "billing.zip"]}>
        <CascaderChips ref={anchor} placeholder="Select attributes" />
        <CascaderContent anchor={anchor}>
          <CascaderPanel>
            <CascaderNav><CascaderBreadcrumb /><CascaderInput /></CascaderNav>
            <CascaderEmpty />
            <CascaderList><CascaderItems /></CascaderList>
            <CascaderStatus />
          </CascaderPanel>
        </CascaderContent>
      </Cascader>
    </div>
  )
}
