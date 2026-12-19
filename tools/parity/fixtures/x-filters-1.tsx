// Les lignes du constructeur et les deux surfaces d'une regle, posees par la page.
import { useState } from "react"
import { Filters } from "@/registry-reui/bases/base/reui/filters/filters"
import { FilterAdvancedRow } from "@/registry-reui/bases/base/reui/filters/filters-advanced"
import { FilterOperatorPopover, FilterValuePopover } from "@/registry-reui/bases/base/reui/filters/filters-chip"
import { useFilterState } from "@/registry-reui/bases/base/reui/filters/filters-context"
import { DEFAULT_FILTER_OPERATORS, getFilterOperator } from "@/registry-reui/bases/base/reui/filters/filters-operators"
import { createFilterQuery, createFilterRule } from "@/registry-reui/bases/base/reui/filters/filters-query"
import type { FilterField, FilterQuery, FilterRule } from "@/registry-reui/bases/base/reui/filters/filters-types"
import { Button } from "@/registry/bases/base/ui/button"

const fields: FilterField[] = [
  { id: "title", label: "Title", type: "text" },
  { id: "status", label: "Status", type: "select", options: [{ value: "todo", label: "To do" }, { value: "done", label: "Done" }, { value: "late", label: "Late" }] },
  { id: "points", label: "Points", type: "number" },
]

function Rows() {
  const { query } = useFilterState()
  return (
    <div className="flex w-full flex-col gap-3">
      {query.rules.map((rule, index) => (
        <FilterAdvancedRow key={rule.id} rule={rule as FilterRule} position={{ index, parentId: query.id, combinator: query.combinator, depth: 1 }} />
      ))}
      {(query.rules as FilterRule[]).map((rule) => {
        const field = fields.find((field) => field.id === rule.path[0])!
        return (
          <div key={rule.id} className="flex items-center gap-2">
            <span>{field.label}</span>
            <FilterOperatorPopover rule={rule} field={field} className="min-w-60" trigger={<Button variant="secondary">{rule.operator || "Condition"}</Button>} />
            <FilterValuePopover rule={rule} field={field} operator={getFilterOperator(DEFAULT_FILTER_OPERATORS[field.type!], rule.operator)} className="p-2" trigger={<Button variant="ghost">{String(rule.value ?? "Value")}</Button>} />
          </div>
        )
      })}
    </div>
  )
}

export default function Pattern() {
  const [query, setQuery] = useState<FilterQuery>(() => createFilterQuery([
    createFilterRule({ id: "r1", path: ["title"], operator: "contains", value: "Nova" }),
    createFilterRule({ id: "r2", path: ["status"], operator: "is", value: "todo" }),
    createFilterRule({ id: "r3", path: ["points"], operator: "empty" }),
  ]))
  return (
    <div className="w-full max-w-3xl p-4">
      <Filters fields={fields} query={query} onQueryChange={setQuery} reorderable><Rows /></Filters>
    </div>
  )
}
