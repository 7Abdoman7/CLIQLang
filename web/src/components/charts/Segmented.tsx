export function Segmented<T extends string>({ label, options, value, onChange, mono = false }: {
  label: string; options: readonly { id: T; label: string }[]; value: T; onChange: (v: T) => void; mono?: boolean
}) {
  return (
    <div role="group" aria-label={label} className="flex w-full gap-1 rounded-lg bg-surface-2 p-1 sm:w-auto sm:flex-wrap">
      {options.map((o) => (
        <button key={o.id} type="button" aria-pressed={value === o.id} onClick={() => onChange(o.id)}
          className={`flex-1 whitespace-nowrap rounded-md px-1 py-2.5 text-[13px] max-[359px]:px-0 max-[359px]:text-[11px] transition-colors sm:flex-none sm:px-3 sm:py-1.5 sm:text-sm ${mono ? 'font-mono' : ''} ${value === o.id ? 'bg-brand text-white' : 'text-ink-muted hover:text-ink'}`}>
          {o.label}
        </button>
      ))}
    </div>
  )
}
