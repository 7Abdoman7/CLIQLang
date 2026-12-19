import { forwardRef } from 'react'
import mark from '@/data/mark.json'

type Rect = [number, number, string]
const rects = mark as Rect[]

/** The pixel Q: 6 layers of 15 squares (5 cyan shadow layers, then the blue front layer). */
export const PixelQ = forwardRef<SVGSVGElement, { className?: string; title?: string }>(function PixelQ(
  { className, title },
  ref,
) {
  return (
    <svg ref={ref} viewBox="0 0 82 82" className={className} role={title ? 'img' : undefined} aria-hidden={title ? undefined : true}>
      {title && <title>{title}</title>}
      {Array.from({ length: 6 }, (_, layer) => (
        <g key={layer} data-layer={layer}>
          {rects.slice(layer * 15, layer * 15 + 15).map(([x, y, c], i) => (
            <rect key={i} x={x} y={y} width="15.5" height="15.5" fill={c} />
          ))}
        </g>
      ))}
    </svg>
  )
})
