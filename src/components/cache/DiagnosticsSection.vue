<script setup lang="ts">
import type { DiagnosticsReport } from '@/types/launcher'
import { fmtUpdated } from '@/utils/formatters'

interface Props {
  report: DiagnosticsReport
  loading: boolean
  copied: boolean
}

interface Emits {
  refresh: []
  copyTicket: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()
</script>

<template>
  <div class="flex flex-col gap-4 flex-1 min-h-0">
    <div class="flex items-center justify-between gap-3">
      <div>
        <h2 class="text-[16px] font-semibold text-ink">Crash Diagnostics</h2>
        <p class="text-[12.5px] text-ink-muted mt-0.5">
          Scans your latest <code class="font-mono text-ink-secondary">CitizenFX_log</code> and crash dump files.
        </p>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="btn-secondary h-8 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
          :disabled="props.loading"
          @click="emit('refresh')"
        >
          {{ props.loading ? 'Scanning…' : 'Rescan' }}
        </button>
        <button
          type="button"
          class="btn-prominent h-8 px-3.5 rounded-lg text-[12px] font-semibold cursor-pointer disabled:opacity-45"
          :disabled="!props.report.ticketText"
          @click="emit('copyTicket')"
        >
          {{ props.copied ? 'Copied to Clipboard' : 'Copy Support Report' }}
        </button>
      </div>
    </div>

    <!-- System Summary Strip -->
    <dl class="apple-inset grid grid-cols-4 divide-x divide-border rounded-xl py-2.5 text-[12px]">
      <div class="px-3.5">
        <dt class="text-[11px] font-medium text-ink-muted">System</dt>
        <dd class="font-mono font-medium text-ink mt-0.5 truncate">
          {{ props.report.system.cpuCores }} threads · {{ props.report.system.os }}
        </dd>
      </div>
      <div class="px-3.5">
        <dt class="text-[11px] font-medium text-ink-muted">Available Memory</dt>
        <dd class="font-mono tabular-nums font-medium text-ink mt-0.5">
          {{ props.report.system.ramAvailGb }} / {{ props.report.system.ramTotalGb }} GB
        </dd>
      </div>
      <div class="px-3.5">
        <dt class="text-[11px] font-medium text-ink-muted">Crash Dumps</dt>
        <dd class="font-mono tabular-nums font-medium text-ink mt-0.5">
          {{ props.report.system.crashDumpCount }} {{ props.report.system.crashDumpCount === 1 ? 'file' : 'files' }}
        </dd>
      </div>
      <div class="px-3.5">
        <dt class="text-[11px] font-medium text-ink-muted">Latest Crash</dt>
        <dd class="text-ink mt-0.5 truncate">
          {{ props.report.system.latestCrashMs ? fmtUpdated(props.report.system.latestCrashMs) : '—' }}
        </dd>
      </div>
    </dl>

    <!-- Findings + Log Excerpt -->
    <div class="flex-1 min-h-0 overflow-auto flex flex-col gap-3">
      <div
        v-for="(f, idx) in props.report.findings"
        :key="idx"
        class="apple-inset rounded-xl px-4 py-3 border-l-[3px] flex flex-col gap-1"
        :class="{
          'border-l-bad': f.severity === 'high',
          'border-l-warn': f.severity === 'medium',
          'border-l-accent-text': f.severity === 'info',
        }"
      >
        <div class="flex items-center gap-2">
          <span
            class="text-[11px] font-semibold uppercase tracking-wide"
            :class="{
              'text-bad': f.severity === 'high',
              'text-warn': f.severity === 'medium',
              'text-accent-text': f.severity === 'info',
            }"
          >
            {{ f.severity === 'high' ? 'Critical' : f.severity === 'medium' ? 'Warning' : 'Info' }}
          </span>
          <h3 class="text-[13.5px] font-semibold text-ink">{{ f.title }}</h3>
        </div>
        <p class="text-[12.5px] text-ink-secondary">{{ f.detail }}</p>
        <p class="text-[12px] text-ink-muted">Recommendation: {{ f.advice }}</p>
      </div>

      <div v-if="props.report.logExcerpt" class="flex flex-col gap-1.5">
        <span class="text-[12px] font-medium text-ink-secondary">
          Excerpt from {{ props.report.system.latestLogFile }}
        </span>
        <pre
          class="rounded-xl bg-canvas border border-border p-3 text-[11.5px] font-mono text-ink-muted overflow-auto max-h-[150px] whitespace-pre-wrap break-all select-text"
        >{{ props.report.logExcerpt }}</pre>
      </div>
    </div>
  </div>
</template>
