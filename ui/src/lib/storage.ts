/** localStorage that never throws: a private window or a sandboxed frame may have none. */
export function load<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(`lantern.${key}`);
    return raw == null ? fallback : (JSON.parse(raw) as T);
  } catch {
    return fallback;
  }
}

export function save(key: string, value: unknown): boolean {
  try {
    localStorage.setItem(`lantern.${key}`, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}
