export interface InlineSegment {
  kind: 'text' | 'bold' | 'code'
  text: string
}

export type NoteBlock =
  | { kind: 'heading'; segments: InlineSegment[] }
  | { kind: 'paragraph'; segments: InlineSegment[] }
  | { kind: 'list'; items: InlineSegment[][] }

const NOTES_STOP = /^(?:#{1,6}\s*)?(?:\*\*)?\s*(?:fitur|file|sha-?256)\b/i

function parseInline(text: string): InlineSegment[] {
  return text
    .split(/(\*\*[^*]+\*\*|`[^`]+`)/)
    .filter(Boolean)
    .map((part) => {
      if (part.startsWith('**') && part.endsWith('**') && part.length > 4) {
        return { kind: 'bold' as const, text: part.slice(2, -2) }
      }
      if (part.startsWith('`') && part.endsWith('`') && part.length > 2) {
        return { kind: 'code' as const, text: part.slice(1, -1) }
      }
      return { kind: 'text' as const, text: part }
    })
}

export function parseReleaseNotes(body: string, title: string): NoteBlock[] {
  const blocks: NoteBlock[] = []
  let currentList: InlineSegment[][] | null = null
  let seenFirst = false

  for (const raw of body.split('\n')) {
    const line = raw.trim()
    if (NOTES_STOP.test(line)) break
    if (!line) {
      currentList = null
      continue
    }

    const li = /^[-*]\s+(.*)$/.exec(line)
    if (li) {
      if (!currentList) {
        currentList = []
        blocks.push({ kind: 'list', items: currentList })
      }
      currentList.push(parseInline(li[1]))
      continue
    }

    currentList = null
    const heading = /^#{1,6}\s+(.*)$/.exec(line)
    if (
      heading &&
      !seenFirst &&
      heading[1].trim().toLowerCase() === title.trim().toLowerCase()
    ) {
      seenFirst = true
      continue
    }
    seenFirst = true
    blocks.push({
      kind: heading ? 'heading' : 'paragraph',
      segments: parseInline(heading ? heading[1] : line),
    })
  }

  return blocks
}
