/** localStorage, or nothing at all in private windows. */
export function load<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(`cliq-learn:${key}`)
    return raw === null ? fallback : (JSON.parse(raw) as T)
  } catch {
    return fallback
  }
}
export function save(key: string, value: unknown) {
  try {
    localStorage.setItem(`cliq-learn:${key}`, JSON.stringify(value))
  } catch {
    // progress lasts until you leave
  }
}
