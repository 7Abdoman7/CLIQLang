// What the guide book uses of editors/playground/web/builder.js (plain JavaScript, shared with the playground).
declare module '@builder/builder.js' {
  export type Diagram = { ok: boolean; error?: string; line?: number | null }
  export type DiagramEdit = Record<string, unknown>
  export type Palette = unknown[]
  export type Builder = {
    refresh(): Promise<void>
    highlightLine(line: number | null): void
    undo(): Promise<void>
    redo(): Promise<void>
    ownsUndo(): boolean
    rerun(): boolean
    destroy(): void
  }
  export function createBuilder(root: HTMLElement, host: {
    getText(): string
    setText(text: string): void | Promise<void>
    describe(text: string): Promise<Diagram>
    edit(text: string, edit: DiagramEdit): Promise<Diagram>
    palette(): Promise<Palette>
    revealLine?(line: number | null): void
    showStep?(at: number | null): void
  }): Builder
}
