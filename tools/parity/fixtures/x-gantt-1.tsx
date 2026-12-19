// Des barres posees hors de la vue du Gantt, avec leur contenu et leur element.
import { Gantt, useGantt } from "@/registry-reui/bases/base/reui/gantt/gantt"
import { GanttBar, useGanttBarContext } from "@/registry-reui/bases/base/reui/gantt/gantt-bar"

const at = (day: number, hour = 0) => new Date(2026, 11, day, hour)
const events = [
  { id: "a", title: "Brief", start: at(14), end: at(17), allDay: true, resourceId: "plan", progress: 40, color: "var(--color-blue-500)" },
  { id: "b", title: "Review", start: at(16, 9), end: at(16, 11), resourceId: "plan" },
  { id: "c", title: "Launch", start: at(18), end: at(18), resourceId: "ship" },
  { id: "d", title: "Build", start: at(1), end: at(30), allDay: true, resourceId: "ship", progress: 100, color: "var(--color-rose-500)" },
]

function Content() {
  const { occurrence, isSelected } = useGanttBarContext()
  return <span className="truncate">{occurrence.event.title.toUpperCase()}{isSelected ? " *" : ""}</span>
}

function Bars() {
  const { api } = useGantt()
  const bars = [...api.getOccurrences()].sort((a, b) => (a.event.id < b.event.id ? -1 : 1))
  const range = { start: at(13), end: at(20) }
  const segment = (occurrence: (typeof bars)[number]) => {
    const before = occurrence.start < range.start, after = occurrence.end > range.end
    return { occurrence, day: range.start, isStart: !before, isEnd: !after, continuesBefore: before, continuesAfter: after }
  }
  return (
    <div className="flex w-80 flex-col gap-2 p-4">
      {bars.map((one) => <GanttBar key={one.key} segment={segment(one)} className="h-8" />)}
      <GanttBar segment={segment(bars[0])} labelOutside rowTitle="Plan" />
      <GanttBar segment={segment(bars[3])} className="h-8"><Content /></GanttBar>
      <GanttBar segment={segment(bars[1])} render={<a href="#review" />} className="h-8" />
    </div>
  )
}

export default function Pattern() {
  return (
    <Gantt events={events} resources={[{ id: "plan", title: "Planning" }, { id: "ship", title: "Shipping" }]} defaultDate={at(16)} defaultScale="week" interactions={{ drag: true, resize: true }}>
      <Bars />
    </Gantt>
  )
}
