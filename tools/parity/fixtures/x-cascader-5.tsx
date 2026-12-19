// Colonnes ouvertes au survol, avec un texte deja tape.
import { Cascader, CascaderEmpty, CascaderList, CascaderPanel, CascaderStatus } from "@/registry-reui/bases/base/reui/cascader/cascader"
import { CascaderColumns } from "@/registry-reui/bases/base/reui/cascader/cascader-columns"
import { CascaderBreadcrumb, CascaderInput, CascaderNav } from "@/registry-reui/bases/base/reui/cascader/cascader-nav"

const items = [
  { value: "address", label: "Address", children: [{ value: "address.city", label: "City", children: [{ value: "address.city.zip", label: "Zip" }] }, { value: "address.country", label: "Country" }] },
  { value: "billing", label: "Billing", children: [{ value: "billing.zip", label: "Postcode" }] },
  { value: "closed", label: "Closed", disabled: true, children: [{ value: "closed.a", label: "A" }] },
  { value: "name", label: "Name" },
]

export default function Pattern() {
  return (
    <div className="w-full max-w-2xl p-4">
      <Cascader items={items} inline mode="columns" expandTrigger="hover" defaultInputValue="s">
        <CascaderPanel>
          <CascaderNav><CascaderBreadcrumb /><CascaderInput /></CascaderNav>
          <CascaderColumns />
          <CascaderStatus />
        </CascaderPanel>
      </Cascader>
    </div>
  )
}
