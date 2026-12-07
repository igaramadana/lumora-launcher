<script setup lang="ts">
import { computed } from 'vue'
import type { Gate, GateLiveState } from '@/types/launcher'

interface Props {
  gate: Gate
  state: GateLiveState
  connecting: boolean
  primary: boolean
}

interface Emits {
  connect: [gateId: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const ratingBadgeClass = computed(() => {
  if (props.state.level === 0) return 'bg-bad/15 text-bad'
  if (props.state.level === 1) return 'bg-warn/15 text-warn'
  if (props.state.level === 2 || props.state.level === 3) {
    return 'bg-good/15 text-good'
  }
  return 'bg-white/[0.06] text-ink-muted'
})

const ratingDotClass = computed(() => {
  if (props.state.level === 0) return 'bg-bad'
  if (props.state.level === 1) return 'bg-warn'
  if (props.state.level === 2 || props.state.level === 3) return 'bg-good'
  return 'bg-ink-muted'
})

const avgText = computed(() =>
  props.state.avg !== null ? `${props.state.avg.toFixed(0)}` : '—',
)
const jitterText = computed(() =>
  props.state.jitter !== null ? `${props.state.jitter.toFixed(0)} ms` : '—',
)
const lossText = computed(() =>
  props.state.loss !== null ? `${props.state.loss.toFixed(0)}%` : '—',
)
const minMaxText = computed(() =>
  props.state.min !== null && props.state.max !== null
    ? `${props.state.min.toFixed(0)} / ${props.state.max.toFixed(0)}`
    : '—',
)
</script>

<template>
  <article
    class="rounded-2xl p-5 flex flex-col gap-4"
    :class="props.primary ? 'apple-card-hero' : 'apple-card'"
  >
    <!-- Header Row -->
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <div class="flex items-center gap-2">
          <h2 class="text-[16px] font-semibold tracking-[-0.015em] text-ink truncate">
            {{ props.gate.name }}
          </h2>
          <span
            v-if="props.primary"
            class="px-2 py-0.5 rounded-full bg-white/[0.08] text-ink-secondary text-[11px] font-medium shrink-0"
          >
            Primary
          </span>
        </div>
        <p class="text-[12px] font-mono text-ink-muted mt-0.5 truncate">
          {{ props.gate.host }}:{{ props.gate.port }}
        </p>
      </div>

      <span
        class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11.5px] font-semibold shrink-0"
        :class="ratingBadgeClass"
        :title="props.state.error"
      >
        <span class="w-1.5 h-1.5 rounded-full" :class="ratingDotClass" aria-hidden="true" />
        {{ props.state.statusLabel }}
      </span>
    </div>

    <!-- Focal Latency Readout + Inline Telemetry + Primary Action -->
    <div class="flex flex-wrap items-end justify-between gap-5 pt-0.5">
      <div class="flex items-end gap-7">
        <div>
          <span class="block text-[11.5px] font-medium text-ink-muted">Average Latency</span>
          <div class="flex items-baseline gap-1 mt-0.5">
            <strong class="font-mono tabular-nums text-[32px] font-semibold tracking-[-0.03em] leading-none text-ink">
              {{ avgText }}
            </strong>
            <span v-if="props.state.avg !== null" class="text-[12.5px] font-mono text-ink-muted">
              ms
            </span>
          </div>
        </div>

        <dl class="flex items-center divide-x divide-border pb-0.5">
          <div class="px-3.5 first:pl-0 last:pr-0">
            <dt class="text-[11px] font-medium text-ink-muted">Jitter</dt>
            <dd class="text-[13.5px] font-mono tabular-nums font-medium text-ink-secondary mt-0.5">
              {{ jitterText }}
            </dd>
          </div>
          <div class="px-3.5 first:pl-0 last:pr-0">
            <dt class="text-[11px] font-medium text-ink-muted">Packet Loss</dt>
            <dd class="text-[13.5px] font-mono tabular-nums font-medium text-ink-secondary mt-0.5">
              {{ lossText }}
            </dd>
          </div>
          <div class="px-3.5 first:pl-0 last:pr-0">
            <dt class="text-[11px] font-medium text-ink-muted">Min / Max</dt>
            <dd class="text-[13.5px] font-mono tabular-nums font-medium text-ink-secondary mt-0.5">
              {{ minMaxText }}
            </dd>
          </div>
        </dl>
      </div>

      <!-- Single Prominent Action Button (buttons.md › Style) -->
      <button
        type="button"
        class="h-10 px-6 rounded-xl text-[13.5px] font-semibold cursor-pointer disabled:opacity-45 disabled:cursor-default shrink-0"
        :class="props.primary ? 'btn-prominent' : 'btn-secondary'"
        :disabled="props.connecting"
        @click="emit('connect', props.gate.id)"
      >
        {{ props.connecting ? 'Launching…' : `Connect to ${props.gate.name}` }}
      </button>
    </div>

    <!-- Precision 30-Probe Sparkline -->
    <div
      class="apple-inset h-10 rounded-xl px-2.5 py-2 flex items-end gap-[3px]"
      aria-hidden="true"
    >
      <span
        v-for="bar in props.state.bars"
        :key="bar.id"
        class="flex-1 rounded-[2px] min-h-[3px] transition-all duration-150"
        :class="{
          'bg-good': bar.tone === 'ok',
          'bg-warn': bar.tone === 'mid',
          'bg-bad': bar.tone === 'hi',
          'bg-bad/35': bar.tone === 'lost',
        }"
        :style="{ height: `${bar.heightPct}%` }"
      />
    </div>
  </article>
</template>
