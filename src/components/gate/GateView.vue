<script setup lang="ts">
import { computed } from 'vue'
import type { Gate, GateLiveState, Metrics, PreflightStatus, WatchState } from '@/types/launcher'
import { fmtBytes } from '@/utils/formatters'
import AppleSwitch from '@/components/ui/AppleSwitch.vue'
import GateCard from './GateCard.vue'
import PlayerChart from './PlayerChart.vue'

interface Props {
  gates: readonly Gate[]
  gateStates: Readonly<Record<string, GateLiveState>>
  testingAll: boolean
  connecting: boolean
  connectStatus: string
  metrics: Metrics
  preflight: PreflightStatus
  killing: boolean
  watchState: WatchState
}

interface Emits {
  retest: []
  connect: [gateId: string]
  killFivem: []
  toggleWatch: [watching: boolean, autoConnect: boolean]
  testToast: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const FALLBACK_STATE: GateLiveState = {
  statusLabel: 'Not Tested',
  level: null,
  ok: false,
  avg: null,
  jitter: null,
  loss: null,
  min: null,
  max: null,
  error: '',
  bars: [],
}

const primaryGateId = computed(() => {
  if (props.gates.length === 0) return ''
  let bestId = props.gates[0].id
  let bestAvg = Infinity
  for (const g of props.gates) {
    const st = props.gateStates[g.id]
    if (st?.ok && st.avg !== null && st.avg < bestAvg) {
      bestAvg = st.avg
      bestId = g.id
    }
  }
  return bestId
})

const diskLabel = computed(() =>
  props.preflight.freeDiskBytes > 0 ? `${fmtBytes(props.preflight.freeDiskBytes)} free` : '—',
)
</script>

<template>
  <section class="h-full flex flex-col gap-4">
    <!-- Pane Header -->
    <div class="flex items-end justify-between gap-4">
      <div>
        <h1 class="text-[24px] font-semibold tracking-[-0.025em] text-ink leading-tight">
          Lumora Roleplay
        </h1>
        <p class="text-[13px] text-ink-muted mt-0.5">
          Check connection health, verify system readiness, and join the city.
        </p>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        <button
          type="button"
          class="h-8 px-3.5 rounded-lg text-[12.5px] font-medium transition-colors cursor-pointer"
          :class="
            props.watchState.watching
              ? 'bg-accent-soft border border-accent/40 text-accent-text'
              : 'btn-secondary text-ink-secondary hover:text-ink'
          "
          title="Send a Windows notification when the server comes online"
          @click="emit('toggleWatch', !props.watchState.watching, props.watchState.autoConnect)"
        >
          {{ props.watchState.watching ? 'Watching Server…' : 'Notify When Online' }}
        </button>

        <button
          type="button"
          class="btn-secondary h-8 px-3.5 rounded-lg text-[12.5px] font-medium disabled:opacity-45 disabled:cursor-default cursor-pointer"
          :disabled="props.testingAll"
          @click="emit('retest')"
        >
          {{ props.testingAll ? 'Checking…' : 'Check Network' }}
        </button>
      </div>
    </div>

    <!-- Pre-Flight System Readiness Strip -->
    <div
      class="apple-card px-4 py-2.5 rounded-xl flex flex-wrap items-center justify-between gap-3 text-[12px]"
    >
      <div class="flex flex-wrap items-center gap-4">
        <span class="font-semibold text-ink-muted">Pre-Flight</span>

        <span class="inline-flex items-center gap-1.5">
          <span
            class="w-2 h-2 rounded-full"
            :class="props.preflight.discordRunning ? 'bg-good' : 'bg-warn'"
            aria-hidden="true"
          />
          <span :class="props.preflight.discordRunning ? 'text-ink' : 'text-warn'">
            Discord {{ props.preflight.discordRunning ? 'Running' : 'Not Running' }}
          </span>
        </span>

        <span class="inline-flex items-center gap-1.5">
          <span
            class="w-2 h-2 rounded-full"
            :class="props.preflight.steamRunning ? 'bg-good' : 'bg-ink-muted/60'"
            aria-hidden="true"
          />
          <span :class="props.preflight.steamRunning ? 'text-ink' : 'text-ink-muted'">
            Steam {{ props.preflight.steamRunning ? 'Running' : 'Closed' }}
          </span>
        </span>

        <span class="inline-flex items-center gap-1.5">
          <span
            class="w-2 h-2 rounded-full"
            :class="props.preflight.fivemRunning ? 'bg-warn' : 'bg-good'"
            aria-hidden="true"
          />
          <span :class="props.preflight.fivemRunning ? 'text-warn' : 'text-ink'">
            FiveM {{ props.preflight.fivemRunning ? 'Running' : 'Ready' }}
          </span>
        </span>

        <span
          v-if="props.preflight.freeDiskBytes > 0"
          class="font-mono tabular-nums text-ink-muted"
          title="Available disk space on your FiveM drive"
        >
          Storage: {{ diskLabel }}
        </span>
      </div>

      <div class="flex items-center gap-3">
        <div
          v-if="props.watchState.watching"
          class="inline-flex items-center gap-2 text-[12px] text-ink-secondary"
        >
          <span>Auto-Connect</span>
          <AppleSwitch
            :model-value="props.watchState.autoConnect"
            tone="accent"
            label="Auto-connect when server is online"
            @update:model-value="(v) => emit('toggleWatch', true, v)"
          />
        </div>

        <button
          v-if="props.preflight.fivemRunning"
          type="button"
          class="btn-destructive h-7 px-3 rounded-lg text-[12px] font-medium cursor-pointer disabled:opacity-50"
          :disabled="props.killing"
          @click="emit('killFivem')"
        >
          {{ props.killing ? 'Quitting…' : 'Force Quit FiveM' }}
        </button>

        <button
          v-else-if="props.watchState.watching"
          type="button"
          class="btn-secondary h-7 px-2.5 rounded-lg text-[12px] font-medium cursor-pointer"
          @click="emit('testToast')"
        >
          Test Notification
        </button>
      </div>
    </div>

    <!-- Signature Gate Card(s) -->
    <div
      class="grid gap-4 shrink-0"
      :class="props.gates.length === 1 ? 'grid-cols-1' : 'grid-cols-2'"
    >
      <GateCard
        v-for="gate in props.gates"
        :key="gate.id"
        :gate="gate"
        :state="props.gateStates[gate.id] ?? FALLBACK_STATE"
        :connecting="props.connecting"
        :primary="gate.id === primaryGateId"
        @connect="emit('connect', $event)"
      />
    </div>

    <!-- Live Action Feedback -->
    <div
      v-if="props.connectStatus"
      role="status"
      aria-live="polite"
      class="px-3.5 py-2 rounded-xl bg-accent-soft border border-accent/25 text-[12.5px] text-accent-text"
    >
      {{ props.connectStatus }}
    </div>

    <!-- 24-Hour Player Activity Chart -->
    <PlayerChart :metrics="props.metrics" />
  </section>
</template>
