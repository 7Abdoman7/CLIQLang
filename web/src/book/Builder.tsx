// The playground's click-and-drag circuit builder (ADR-071) in the guide book. The text stays the only
// model: this hands the builder the text, and the builder hands back the edited one.
import { useEffect, useRef, type RefObject } from 'react'
import { createBuilder, type Builder as Handle, type Diagram, type DiagramEdit, type Palette } from '@builder/builder.js'
import '@builder/builder.css'
import { openCore } from './runner'

export type BuilderHandle = Handle

export default function Builder({ value, handleRef, onEdit, onLine, onStep }: {
  value: string
  handleRef: RefObject<Handle | null>
  /** `stepped`: the slider is short of the end, so `onStep` follows with what to run */
  onEdit: (text: string, stepped: boolean) => void
  onLine: (line: number | null) => void
  onStep: (text: string, note?: string) => void
}) {
  const root = useRef<HTMLDivElement>(null)
  const text = useRef(value)
  const host = useRef({ onEdit, onLine, onStep })
  useEffect(() => { host.current = { onEdit, onLine, onStep } })

  useEffect(() => {
    const core = openCore()
    let timer = 0
    let step: number | null = null
    const failed = (e: Error) => ({ ok: false as const, line: null, error: e.message })
    const builder = createBuilder(root.current!, {
      getText: () => text.current,
      setText: (next) => { text.current = next; host.current.onEdit(next, step !== null) },
      describe: (src) => core.call<Diagram>('diagram', src).catch(failed),
      edit: (src, edit: DiagramEdit) => core.call<Diagram>('diagramEdit', src, edit).catch(failed),
      palette: () => core.call<Palette>('palette').catch(() => []),
      revealLine: (line) => host.current.onLine(line),
      // the slider: the same run, on the text cut after that step
      showStep: (at) => {
        step = at
        clearTimeout(timer)
        timer = window.setTimeout(async () => {
          const src = text.current
          if (at === null) return host.current.onStep(src)
          const part = await core.call<{ ok: boolean; text?: string; error?: string }>('diagramPrefix', src, at).catch(failed)
          if (part.ok && 'text' in part && part.text !== undefined) host.current.onStep(part.text, `After step ${at}. Move the step slider to the end for the whole circuit.`)
          else host.current.onStep(src, 'This step cannot be run on its own, so this is the whole circuit.')
        }, 120)
      },
    })
    handleRef.current = builder
    return () => {
      clearTimeout(timer)
      handleRef.current = null
      builder.destroy()
      core.close()
    }
  }, [handleRef])

  // typed, reset, or loaded: read it again, once the typing pauses
  useEffect(() => {
    if (value === text.current) return
    text.current = value
    const timer = window.setTimeout(() => { void handleRef.current?.refresh() }, 250)
    return () => clearTimeout(timer)
  }, [value, handleRef])

  // the page's smooth scrolling must not take the wheel from a diagram that scrolls up and down
  return (
    <div ref={root} onWheel={(e) => {
      const view = (e.target as Element).closest('.cb-view')
      if (view && view.scrollHeight > view.clientHeight) e.stopPropagation()
    }} />
  )
}
