<script setup lang="ts">
import { computed, onMounted, onUnmounted } from 'vue'
import type { LauncherStatus, ReleaseNotes, UpdateProgress } from '@/types/launcher'
import { fmtBytes } from '@/utils/formatters'
import { parseReleaseNotes } from '@/utils/releaseNotes'

interface Props {
  status: LauncherStatus
  updating: boolean
  retrying: boolean
  showManualFallback: boolean
  errorOverride: string
  updateProgress: UpdateProgress | null
  notes: ReleaseNotes | null
}

interface Emits {
  startUpdate: []
  manualDownload: []
  close: []
  retry: []
  quit: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const STATE_LABEL: Record<string, string> = {
  update: 'Update Available',
  force: 'Update Required',
  maintenance: 'Maintenance',
  disabled: 'Unavailable',
  offline: 'Offline',
  checking: 'Checking for Updates',
}

const stateLabel = computed(() => STATE_LABEL[props.status.state] ?? '')

const displayMessage = computed(() => {
  if (props.updating) {
    return 'Downloading update. Lumora Launcher will restart automatically once installed.'
  }
  if (props.errorOverride) return props.errorOverride
  if (props.status.state === 'checking') return 'Verifying the latest version…'
  return props.status.message
})

const progressPct = computed(() => {
  const p = props.updateProgress
  if (!p) return 0
  if (p.state !== 'downloading') return 100
  return p.total > 0 ? Math.min(100, (p.done / p.total) * 100) : 0
})

const progressLabel = computed(() => {
  const p = props.updateProgress
  if (!p) return 'Connecting…'
  if (p.state === 'downloading') {
    if (p.total <= 0 && p.done === 0) return 'Connecting…'
    return `${fmtBytes(p.done)} / ${fmtBytes(p.total)} · ${fmtBytes(p.speed)}/s`
  }
  const map: Record<string, string> = {
    verifying: 'Verifying SHA-256 checksum…',
    applying: 'Installing update…',
    restarting: 'Restarting launcher…',
  }
  return map[p.state] ?? ''
})

const parsedNotes = computed(() => {
  if (!props.notes?.ok || !props.notes.body.trim()) return []
  return parseReleaseNotes(props.notes.body, props.notes.title)
})

const notesHeading = computed(() => {
  if (!props.notes) return ''
  const title = props.notes.title || 'Release Notes'
  if (!props.notes.published) return title
  const dateStr = new Date(props.notes.published).toLocaleDateString('en-US', {
    month: 'long',
    day: 'numeric',
    year: 'numeric',
  })
  return `${title} · ${dateStr}`
})

const showDownloadBtn = computed(
  () =>
    !props.updating &&
    !!props.status.downloadUrl &&
    (props.status.state === 'force' || props.status.state === 'update'),
)
const showCloseBtn = computed(() => !props.updating && props.status.state === 'update')
const showRetryBtn = computed(
  () => !props.updating && ['offline', 'maintenance', 'disabled'].includes(props.status.state),
)
const showQuitBtn = computed(
  () =>
    !props.updating &&
    props.status.blocked &&
    props.status.state !== 'checking' &&
    props.status.state !== 'force',
)

function handleKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape' && showCloseBtn.value) {
    emit('close')
  }
}

onMounted(() => window.addEventListener('keydown', handleKeydown))
onUnmounted(() => window.removeEventListener('keydown', handleKeydown))
</script>

<template>
  <div
    role="dialog"
    aria-modal="true"
    aria-labelledby="status-dialog-title"
    class="overlay-scrim fixed inset-0 z-50 bg-black/60 backdrop-blur-md flex items-center justify-center p-6"
  >
    <div
      class="glass-sheet w-full max-w-[440px] rounded-[20px] p-6 flex flex-col items-center text-center gap-3.5"
    >
      <div
        class="w-12 h-12 rounded-2xl flex items-center justify-center"
        :class="{
          'bg-accent-soft text-accent-text':
            props.status.state === 'update' || props.status.state === 'checking',
          'bg-warn/15 text-warn': props.status.state === 'maintenance',
          'bg-bad/15 text-bad':
            props.status.state === 'force' ||
            props.status.state === 'disabled' ||
            props.status.state === 'offline',
        }"
      >
        <svg
          class="w-6 h-6"
          :class="{ 'animate-spin': props.status.state === 'checking' }"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.8"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
        >
          <path v-if="props.status.state === 'update'" d="M12 19V5M5 12l7-7 7 7" />
          <path v-else-if="props.status.state === 'maintenance'" d="M9 5v14M15 5v14" />
          <template v-else-if="props.status.state === 'disabled'">
            <circle cx="12" cy="12" r="9" />
            <path d="M5.6 5.6l12.8 12.8" />
          </template>
          <path v-else-if="props.status.state === 'checking'" d="M12 3a9 9 0 1 0 9 9" />
          <template v-else>
            <path d="M12 8v5M12 17h.01" />
            <circle cx="12" cy="12" r="9" />
          </template>
        </svg>
      </div>

      <span class="text-[11px] font-semibold uppercase tracking-[0.1em] text-ink-muted">
        {{ stateLabel }}
      </span>

      <h2 id="status-dialog-title" class="text-[19px] font-semibold text-ink tracking-tight leading-snug">
        {{ props.status.title }}
      </h2>
      <p class="text-[13px] text-ink-secondary leading-relaxed max-w-[38ch]">
        {{ displayMessage }}
      </p>

      <div
        v-if="props.status.state !== 'checking'"
        class="text-[12px] font-mono tabular-nums text-ink-muted flex flex-wrap items-center justify-center gap-2"
      >
        <span>Current <b class="text-ink">v{{ props.status.current }}</b></span>
        <template v-if="props.status.latest">
          <span>·</span>
          <span>Latest <b class="text-accent-text">v{{ props.status.latest }}</b></span>
        </template>
        <template v-if="props.status.state === 'force' && props.status.minimum">
          <span>·</span>
          <span>Minimum <b class="text-warn">v{{ props.status.minimum }}</b></span>
        </template>
      </div>

      <div
        v-if="parsedNotes.length > 0"
        class="apple-inset w-full max-h-[168px] overflow-auto text-left rounded-xl p-3.5 text-[12px] text-ink-secondary flex flex-col gap-1.5"
      >
        <div class="text-[12px] font-semibold text-accent-text border-b border-border pb-1.5 mb-0.5">
          {{ notesHeading }}
        </div>
        <template v-for="(block, idx) in parsedNotes" :key="idx">
          <h4 v-if="block.kind === 'heading'" class="font-semibold text-ink mt-1">
            <template v-for="(seg, sIdx) in block.segments" :key="sIdx">
              <strong v-if="seg.kind === 'bold'">{{ seg.text }}</strong>
              <code v-else-if="seg.kind === 'code'" class="text-accent-text font-mono">
                {{ seg.text }}
              </code>
              <template v-else>{{ seg.text }}</template>
            </template>
          </h4>
          <p v-else-if="block.kind === 'paragraph'" class="leading-relaxed">
            <template v-for="(seg, sIdx) in block.segments" :key="sIdx">
              <strong v-if="seg.kind === 'bold'" class="text-ink">{{ seg.text }}</strong>
              <code v-else-if="seg.kind === 'code'" class="text-accent-text font-mono">
                {{ seg.text }}
              </code>
              <template v-else>{{ seg.text }}</template>
            </template>
          </p>
          <ul v-else class="list-disc pl-4 space-y-1">
            <li v-for="(item, liIdx) in block.items" :key="liIdx">
              <template v-for="(seg, sIdx) in item" :key="sIdx">
                <strong v-if="seg.kind === 'bold'" class="text-ink">{{ seg.text }}</strong>
                <code v-else-if="seg.kind === 'code'" class="text-accent-text font-mono">
                  {{ seg.text }}
                </code>
                <template v-else>{{ seg.text }}</template>
              </template>
            </li>
          </ul>
        </template>
      </div>

      <div v-if="props.updating" class="w-full flex flex-col gap-1.5 mt-1">
        <div class="h-2 rounded-full bg-white/[0.08] overflow-hidden">
          <div
            class="h-full rounded-full bg-accent transition-all duration-200"
            :style="{ width: `${progressPct}%` }"
          />
        </div>
        <div class="text-[11.5px] font-mono tabular-nums text-ink-muted">{{ progressLabel }}</div>
      </div>

      <div class="flex flex-wrap items-center justify-center gap-2 pt-1.5 w-full">
        <button
          v-if="showCloseBtn"
          type="button"
          class="btn-secondary h-9 px-4 rounded-xl text-[13px] font-medium cursor-pointer"
          @click="emit('close')"
        >
          Later
        </button>

        <button
          v-if="showQuitBtn"
          type="button"
          class="btn-secondary h-9 px-4 rounded-xl text-[13px] font-medium cursor-pointer"
          @click="emit('quit')"
        >
          Quit
        </button>

        <button
          v-if="props.showManualFallback && !props.updating && props.status.downloadUrl"
          type="button"
          class="btn-secondary h-9 px-4 rounded-xl text-[13px] font-medium cursor-pointer"
          @click="emit('manualDownload')"
        >
          Download Manually…
        </button>

        <button
          v-if="showDownloadBtn"
          type="button"
          class="btn-prominent h-9 px-5 rounded-xl text-[13px] font-semibold cursor-pointer"
          @click="emit('startUpdate')"
        >
          {{ props.status.selfUpdate ? 'Update Now' : 'Download Update…' }}
        </button>

        <button
          v-if="showRetryBtn"
          type="button"
          class="btn-prominent h-9 px-5 rounded-xl text-[13px] font-semibold disabled:opacity-50 cursor-pointer"
          :disabled="props.retrying"
          @click="emit('retry')"
        >
          {{ props.retrying ? 'Checking…' : 'Check Again' }}
        </button>
      </div>
    </div>
  </div>
</template>
