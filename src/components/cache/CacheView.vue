<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import type { CacheInfo, CleanerScan, DiagnosticsReport, DlProgress } from '@/types/launcher'
import { fmtBytes, fmtEta, fmtUpdated, shortPath } from '@/utils/formatters'
import CacheCleanerSection from './CacheCleanerSection.vue'
import DiagnosticsSection from './DiagnosticsSection.vue'

type MaintenanceSubTab = 'download' | 'cleaner' | 'diagnostics'

interface Props {
  info: CacheInfo
  progress: DlProgress
  totalSize: number
  isDownloading: boolean
  isDone: boolean
  downloadLabel: string
  extracting: boolean
  message: string
  messageKind: '' | 'ok' | 'err'
  cleanerScan: CleanerScan
  cleanerLoading: boolean
  cleaning: boolean
  killing: boolean
  cleanMsg: string
  cleanMsgKind: '' | 'ok' | 'err'
  diagnostics: DiagnosticsReport
  diagLoading: boolean
  copied: boolean
}

interface Emits {
  pickDir: []
  pickFivem: []
  start: []
  pause: []
  extract: []
  openDir: []
  rescanCleaner: []
  cleanCache: [ids: string[]]
  killFivem: []
  refreshDiagnostics: []
  copyTicket: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const subTab = shallowRef<MaintenanceSubTab>('download')

function openSubTab(tab: MaintenanceSubTab) {
  subTab.value = tab
  if (tab === 'cleaner') emit('rescanCleaner')
  if (tab === 'diagnostics') emit('refreshDiagnostics')
}

const versionText = computed(() =>
  props.info.binVersion ? `v${props.info.binVersion}` : 'No Version',
)
const sizeText = computed(() => (props.info.size > 0 ? fmtBytes(props.info.size) : '—'))
const updatedText = computed(() => fmtUpdated(props.info.updated))
const dirText = computed(() => (props.info.dir ? shortPath(props.info.dir, 50) : '—'))
const fivemText = computed(() =>
  props.info.fivem ? shortPath(props.info.fivem, 50) : 'Not set — choose your FiveM.app folder',
)
const targetText = computed(() => (props.info.target ? shortPath(props.info.target, 50) : '—'))
const percentClamped = computed(() => Math.min(100, Math.max(0, props.progress.percent || 0)))
const messageClass = computed(() =>
  props.messageKind === 'err'
    ? 'text-bad'
    : props.messageKind === 'ok'
      ? 'text-good'
      : 'text-ink-secondary',
)
</script>

<template>
  <section class="h-full flex flex-col gap-4">
    <div class="flex flex-wrap items-end justify-between gap-4">
      <div>
        <h1 class="text-[24px] font-semibold tracking-[-0.025em] text-ink leading-tight">
          Maintenance
        </h1>
        <p class="text-[13px] text-ink-muted mt-0.5">
          Download cache archives, clear stale FiveM files, or inspect crash diagnostics.
        </p>
      </div>

      <!-- Apple Segmented Control -->
      <div
        role="tablist"
        aria-label="Maintenance tools"
        class="glass-segmented inline-flex items-center p-[3px] rounded-[10px] gap-0.5 shrink-0"
      >
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'download'"
          class="h-7 px-3 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'download'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="openSubTab('download')"
        >
          Cache Download
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'cleaner'"
          class="h-7 px-3 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'cleaner'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="openSubTab('cleaner')"
        >
          Cache Cleaner
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'diagnostics'"
          class="h-7 px-3 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'diagnostics'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="openSubTab('diagnostics')"
        >
          Crash Diagnostics
        </button>
      </div>
    </div>

    <div class="apple-card flex-1 min-h-0 rounded-2xl p-6 flex flex-col">
      <!-- Sub-tab 1: Cache Downloader -->
      <div v-show="subTab === 'download'" class="flex flex-col gap-5 flex-1 min-h-0 overflow-auto">
        <div class="flex items-center justify-between gap-3">
          <div class="flex items-center gap-2.5">
            <h2 class="text-[16px] font-semibold text-ink">Cache Package</h2>
            <span
              class="px-2.5 py-0.5 rounded-full bg-white/[0.07] text-ink-secondary text-[11.5px] font-mono font-medium"
            >
              {{ versionText }}
            </span>
          </div>
          <button
            type="button"
            class="btn-secondary h-8 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
            @click="emit('openDir')"
          >
            Reveal in Explorer…
          </button>
        </div>

        <dl class="divide-y divide-border text-[13px]">
          <div class="py-2.5 first:pt-0 flex items-center justify-between gap-4">
            <dt class="w-[180px] shrink-0 text-ink-muted">Package Size</dt>
            <dd class="flex-1 font-mono tabular-nums text-ink">{{ sizeText }}</dd>
          </div>
          <div class="py-2.5 flex items-center justify-between gap-4">
            <dt class="w-[180px] shrink-0 text-ink-muted">Last Updated</dt>
            <dd class="flex-1 text-ink">{{ updatedText }}</dd>
          </div>
          <div class="py-2.5 flex items-center justify-between gap-4">
            <dt class="w-[180px] shrink-0 text-ink-muted">Download Folder</dt>
            <dd class="flex-1 min-w-0 truncate font-mono text-[12.5px] text-ink" :title="props.info.dir">
              {{ dirText }}
            </dd>
            <button
              type="button"
              class="btn-secondary h-7 px-3 rounded-lg text-[12px] font-medium cursor-pointer shrink-0"
              @click="emit('pickDir')"
            >
              Choose…
            </button>
          </div>
          <div class="py-2.5 flex items-center justify-between gap-4">
            <dt class="w-[180px] shrink-0 text-ink-muted">FiveM Application Data</dt>
            <dd
              class="flex-1 min-w-0 truncate font-mono text-[12.5px]"
              :class="props.info.fivem ? 'text-ink' : 'text-warn'"
              :title="props.info.fivem"
            >
              {{ fivemText }}
            </dd>
            <button
              type="button"
              class="btn-secondary h-7 px-3 rounded-lg text-[12px] font-medium cursor-pointer shrink-0"
              @click="emit('pickFivem')"
            >
              Browse…
            </button>
          </div>
          <div class="py-2.5 last:pb-0 flex items-center justify-between gap-4">
            <dt class="w-[180px] shrink-0 text-ink-muted">Extract Destination</dt>
            <dd class="flex-1 min-w-0 truncate font-mono text-[12.5px] text-ink-muted" :title="props.info.target">
              {{ targetText }}
            </dd>
          </div>
        </dl>

        <div class="flex flex-col gap-3 pt-2 border-t border-border">
          <div
            class="h-2 rounded-full bg-white/[0.08] overflow-hidden"
            role="progressbar"
            :aria-valuenow="Math.round(percentClamped)"
            aria-valuemin="0"
            aria-valuemax="100"
          >
            <div
              class="h-full rounded-full bg-accent transition-all duration-300"
              :style="{ width: `${percentClamped}%` }"
            />
          </div>

          <dl class="apple-inset grid grid-cols-4 divide-x divide-border rounded-xl py-2.5">
            <div class="px-4">
              <dt class="text-[11px] font-medium text-ink-muted">Progress</dt>
              <dd class="text-[17px] font-mono tabular-nums font-semibold text-ink mt-0.5">
                {{ percentClamped.toFixed(1) }}%
              </dd>
            </div>
            <div class="px-4">
              <dt class="text-[11px] font-medium text-ink-muted">Downloaded</dt>
              <dd class="text-[13px] font-mono tabular-nums font-medium text-ink mt-1">
                {{ fmtBytes(props.progress.downloaded) }} / {{ fmtBytes(props.totalSize) }}
              </dd>
            </div>
            <div class="px-4">
              <dt class="text-[11px] font-medium text-ink-muted">Speed</dt>
              <dd class="text-[13px] font-mono tabular-nums font-medium text-ink mt-1">
                {{ props.progress.speed > 0 ? `${fmtBytes(props.progress.speed)}/s` : '—' }}
              </dd>
            </div>
            <div class="px-4">
              <dt class="text-[11px] font-medium text-ink-muted">Remaining</dt>
              <dd class="text-[13px] font-mono tabular-nums font-medium text-ink mt-1">
                {{ props.isDownloading ? fmtEta(props.progress.eta) : '—' }}
              </dd>
            </div>
          </dl>
        </div>

        <p
          v-if="props.message"
          role="status"
          aria-live="polite"
          class="text-[12.5px] font-medium leading-relaxed"
          :class="messageClass"
        >
          {{ props.message }}
        </p>

        <div class="flex flex-wrap items-center gap-2.5">
          <button
            type="button"
            class="h-9 px-5 rounded-xl text-[13px] font-semibold cursor-pointer disabled:opacity-45 disabled:cursor-default"
            :class="props.isDone ? 'btn-secondary' : 'btn-prominent'"
            :disabled="props.isDownloading || props.isDone"
            @click="emit('start')"
          >
            {{ props.downloadLabel }}
          </button>
          <button
            type="button"
            class="btn-secondary h-9 px-4 rounded-xl text-[13px] font-medium disabled:opacity-45 cursor-pointer"
            :disabled="!props.isDownloading"
            @click="emit('pause')"
          >
            Pause
          </button>
          <button
            type="button"
            class="h-9 px-5 rounded-xl text-[13px] font-semibold cursor-pointer disabled:opacity-45"
            :class="props.isDone && !props.extracting ? 'btn-prominent' : 'btn-secondary'"
            :disabled="!props.isDone || props.extracting"
            @click="emit('extract')"
          >
            Extract to FiveM
          </button>
        </div>
      </div>

      <!-- Sub-tab 2: Smart Cache Cleaner -->
      <CacheCleanerSection
        v-show="subTab === 'cleaner'"
        :scan="props.cleanerScan"
        :loading="props.cleanerLoading"
        :cleaning="props.cleaning"
        :killing="props.killing"
        :message="props.cleanMsg"
        :message-kind="props.cleanMsgKind"
        @rescan="emit('rescanCleaner')"
        @clean="emit('cleanCache', $event)"
        @kill-fivem="emit('killFivem')"
      />

      <!-- Sub-tab 3: Crash Diagnostics -->
      <DiagnosticsSection
        v-show="subTab === 'diagnostics'"
        :report="props.diagnostics"
        :loading="props.diagLoading"
        :copied="props.copied"
        @refresh="emit('refreshDiagnostics')"
        @copy-ticket="emit('copyTicket')"
      />
    </div>
  </section>
</template>
