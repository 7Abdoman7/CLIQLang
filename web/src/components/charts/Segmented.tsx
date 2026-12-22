export function Segmented<T extends string>({ label, options, value, onChange, mono = false }: {
  label: string; options: readonly { id: T; label: string }[]; value: T; onChange: (v: T) => void; mono?: boolean
}) {
  return (
    <div role="group" aria-label={label} className="flex flex-wrap gap-1 rounded-lg bg-surface-2 p-1">
      {options.map((o) => (
        <button key={o.id} type="button" aria-pressed={value === o.id} onClick={() => onChange(o.id)}
          className={`rounded-md px-3 py-1.5 text-sm transition-colors ${mono ? 'font-mono' : ''} ${value === o.id ? 'bg-brand text-white' : 'text-ink-muted hover:text-ink'}`}>
          {o.label}
        </button>
      ))}
    </div>
  )
}
