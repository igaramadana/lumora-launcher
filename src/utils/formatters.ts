export function fmtBytes(n: number): string {
  if (!n || n < 0) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  const idx = Math.min(Math.floor(Math.log(n) / Math.log(1024)), units.length - 1)
  const decimals = idx >= 3 ? 2 : idx > 0 ? 1 : 0
  return `${(n / 1024 ** idx).toFixed(decimals)} ${units[idx]}`
}

export function fmtEta(seconds: number | null | undefined): string {
  if (seconds == null || seconds < 0) return '—'
  const h = Math.floor(seconds / 3600)
  const m = Math.floor((seconds % 3600) / 60)
  const s = seconds % 60
  if (h > 0) return `${h}h ${m}m`
  if (m > 0) return `${m}m ${s}s`
  return `${s}s`
}

export function fmtTime24(ms: number): string {
  return new Date(ms).toLocaleTimeString('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
}

export function fmtUpdated(ms: number): string {
  if (!ms) return '—'
  const d = new Date(ms)
  const date = d.toLocaleDateString('en-US', {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
  })
  const time = fmtTime24(ms)
  const days = Math.floor((Date.now() - ms) / 86_400_000)
  const ago = days <= 0 ? 'today' : days === 1 ? '1 day ago' : `${days} days ago`
  return `${date}, ${time} (${ago})`
}

export function shortPath(p: string, maxLen = 30): string {
  if (!p) return ''
  return p.length > maxLen ? `…${p.slice(-(maxLen - 1))}` : p
}

export function nf(n: number): string {
  return Number(n).toLocaleString('en-US')
}
