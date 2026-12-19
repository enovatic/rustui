// Niveaux charges a la demande : recherche a distance, prechargement, chemin d'une valeur pas encore chargee, source qui change.
import { useRef, useState } from "react"
import { Cascader, CascaderContent, CascaderEmpty, CascaderList, CascaderPanel, CascaderStatus, CascaderTrigger } from "@/registry-reui/bases/base/reui/cascader/cascader"
import { CascaderValue } from "@/registry-reui/bases/base/reui/cascader/cascader-nav"
import { CascaderItems } from "@/registry-reui/bases/base/reui/cascader/cascader-item"
import { CascaderBreadcrumb, CascaderInput, CascaderNav } from "@/registry-reui/bases/base/reui/cascader/cascader-nav"
import { Button } from "@/registry/bases/base/ui/button"

const CITIES: Record<string, string[]> = { north: ["Lille", "Roubaix"], south: ["Nice", "Cannes"], west: ["Brest", "Vannes"] }
const region = (value: string) => ({ value, label: value[0].toUpperCase() + value.slice(1), hasChildren: true })
const city = (parent: string, name: string) => ({ value: `${parent}.${name.toLowerCase()}`, label: name })
const pause = () => new Promise((ok) => setTimeout(ok, 120))

export default function Pattern() {
  const [log, setLog] = useState<string[]>([])
  const [source, setSource] = useState("a")
  const broken = useRef(true)
  const say = (line: string) => setLog((log) => [...log, line])
  return (
    <div className="mx-auto flex w-full max-w-sm flex-col gap-3 p-4">
      <Cascader
        items={[]}
        loadKey={source}
        prefetch
        searchDebounce={200}
        defaultValue="south.nice"
        name="city"
        form="profile"
        getChildren={async (node, { reason }) => {
          say(`${reason} ${node?.value ?? "-"}`)
          await pause()
          return node ? CITIES[node.value].map((name) => city(node.value, name)) : Object.keys(CITIES).map(region)
        }}
        onSearch={async (query, { path }) => {
          say(`search ${query} [${path.join()}]`)
          await pause()
          if (query === "br" && broken.current) { broken.current = false; throw new Error("offline") }
          return Object.entries(CITIES).flatMap(([parent, names]) => names.filter((name) => name.toLowerCase().includes(query)).map((name) => city(parent, name)))
        }}
        resolveValue={async (value) => {
          say(`resolve ${value}`)
          await pause()
          const [parent, name] = value.split(".")
          return [region(parent), city(parent, name[0].toUpperCase() + name.slice(1))]
        }}
        onLoadError={(error, { parent, reason }) => say(`${(error as Error).message} ${parent} ${reason}`)}
      >
        <CascaderTrigger render={<Button variant="outline" />}><CascaderValue display="path" placeholder="City" /></CascaderTrigger>
        <CascaderContent>
          <CascaderPanel>
            <CascaderNav><CascaderBreadcrumb /><CascaderInput /></CascaderNav>
            <CascaderEmpty />
            <CascaderList><CascaderItems /></CascaderList>
            <CascaderStatus />
          </CascaderPanel>
        </CascaderContent>
      </Cascader>
      <Button variant="secondary" onClick={() => setSource((source) => source + "a")}>Change source</Button>
      <pre>{log.join("\n")}</pre>
    </div>
  )
}
