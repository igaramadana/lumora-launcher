<script setup lang="ts">
import { computed, shallowRef, useTemplateRef } from 'vue'
import type { Metrics } from '@/types/launcher'
import { fmtTime24, nf } from '@/utils/formatters'

interface Props {
  metrics: Metrics
}

const props = defineProps<Props>()

const chartBoxRef = useTemplateRef<HTMLDivElement>('chartBox')
const hoverIndex = shallowRef<number | null>(null)
const tipLeftPx = shallowRef(0)

const W = 720
const H = 120
const TOP_PAD = 10

const chartData = computed(() => {
  const series = props.metrics.series
  if (series.length < 2) return null

  const t0 = series[0].t
  const t1 = series[series.length - 1].t
  const span = Math.max(1, t1 - t0)
  const maxVal = Math.max(...series.map((s) => s.n), 1) * 1.1

  const pts = series.map((s) => ({
    x: ((s.t - t0) / span) * W,
    y: H - (s.n / maxVal) * (H - TOP_PAD),
    t: s.t,
    n: s.n,
  }))

  let d = `M${pts[0].x},${pts[0].y}`
  for (let i = 1; i < pts.length - 1; i++) {
    const mx = (pts[i].x + pts[i + 1].x) / 2
    const my = (pts[i].y + pts[i + 1].y) / 2
    d += ` Q${pts[i].x},${pts[i].y} ${mx},${my}`
  }
  d += ` L${pts[pts.length - 1].x},${pts[pts.length - 1].y}`

  const labels: Array<{
    key: number
    text: string
    leftPct: number
    align: 'left' | 'center' | 'right'
  }> = []
  const cursor = new Date(t0)
  cursor.setMinutes(0, 0, 0)
  while (cursor.getTime() < t0 || cursor.getHours() % 4 !== 0) {
    cursor.setHours(cursor.getHours() + 1)
  }
  for (let t = cursor.getTime(); t <= t1; t += 4 * 3_600_000) {
    const frac = (t - t0) / span
    labels.push({
      key: t,
      text: fmtTime24(t),
      leftPct: frac * 100,
      align: frac < 0.04 ? 'left' : frac > 0.96 ? 'right' : 'center',
    })
  }

  return {
    pts,
    linePath: d,
    areaPath: `${d} L${W},${H} L0,${H} Z`,
    labels,
  }
})

const hoveredPoint = computed(() => {
  if (hoverIndex.value === null || !chartData.value) return null
  return chartData.value.pts[hoverIndex.value] ?? null
})

function onMouseMove(e: MouseEvent) {
  const data = chartData.value
  const box = chartBoxRef.value
  if (!data || !box) return

  const rect = box.getBoundingClientRect()
  const frac = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width))
  const t0 = data.pts[0].t
  const t1 = data.pts[data.pts.length - 1].t
  const targetT = t0 + frac * (t1 - t0)

  let bestIdx = 0
  let bestDiff = Infinity
  for (let i = 0; i < data.pts.length; i++) {
    const diff = Math.abs(data.pts[i].t - targetT)
    if (diff < bestDiff) {
      bestDiff = diff
      bestIdx = i
    }
  }
  hoverIndex.value = bestIdx
  tipLeftPx.value = Math.min(rect.width - 62, Math.max(62, frac * rect.width))
}

function onMouseLeave() {
  hoverIndex.value = null
}
</script>

<template>
  <section class="apple-card rounded-2xl px-5 pt-4 pb-3.5 flex flex-col gap-3 flex-1 min-h-0">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 class="text-[14px] font-semibold text-ink tracking-[-0.01em]">
        24-Hour Player Activity
      </h2>

      <dl v-if="props.metrics.ok" class="flex items-center gap-4 text-[12px]">
        <div class="flex items-baseline gap-1.5">
          <dt class="text-ink-muted">Peak</dt>
          <dd class="font-mono tabular-nums font-semibold text-ink">{{ nf(props.metrics.peak) }}</dd>
        </div>
        <div class="flex items-baseline gap-1.5">
          <dt class="text-ink-muted">Average</dt>
          <dd class="font-mono tabular-nums font-semibold text-ink">{{ nf(props.metrics.avg) }}</dd>
        </div>
        <div class="flex items-baseline gap-1.5">
          <dt class="text-ink-muted">Low</dt>
          <dd class="font-mono tabular-nums font-semibold text-ink">{{ nf(props.metrics.min) }}</dd>
        </div>
        <div class="flex items-baseline gap-1.5">
          <dt class="text-ink-muted">Global Rank</dt>
          <dd class="font-mono tabular-nums font-semibold text-accent-text">
            #{{ nf(props.metrics.rank) }}
          </dd>
        </div>
      </dl>
      <span v-else class="text-[12px] text-ink-muted">Waiting for 5metrics…</span>
    </div>

    <div
      ref="chartBox"
      class="relative flex-1 min-h-[112px]"
      @mousemove="onMouseMove"
      @mouseleave="onMouseLeave"
    >
      <svg
        v-if="chartData"
        class="w-full h-full block"
        :viewBox="`0 0 ${W} ${H}`"
        preserveAspectRatio="none"
      >
        <defs>
          <linearGradient id="lumoraChartArea" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="#8B5CF6" stop-opacity="0.28" />
            <stop offset="100%" stop-color="#8B5CF6" stop-opacity="0.0" />
          </linearGradient>
        </defs>

        <line
          x1="0"
          :x2="W"
          :y1="H * 0.3"
          :y2="H * 0.3"
          stroke="rgba(255,255,255,0.06)"
          stroke-width="1"
          vector-effect="non-scaling-stroke"
        />
        <line
          x1="0"
          :x2="W"
          :y1="H * 0.65"
          :y2="H * 0.65"
          stroke="rgba(255,255,255,0.06)"
          stroke-width="1"
          vector-effect="non-scaling-stroke"
        />

        <path :d="chartData.areaPath" fill="url(#lumoraChartArea)" />
        <path
          :d="chartData.linePath"
          fill="none"
          stroke="#A78BFA"
          stroke-width="2"
          vector-effect="non-scaling-stroke"
        />

        <line
          v-if="hoveredPoint"
          :x1="hoveredPoint.x"
          :x2="hoveredPoint.x"
          y1="0"
          :y2="H"
          stroke="rgba(255,255,255,0.28)"
          stroke-width="1"
          stroke-dasharray="3 3"
          vector-effect="non-scaling-stroke"
        />
      </svg>

      <div
        v-else
        class="apple-inset w-full h-full rounded-xl flex items-center justify-center text-[12px] text-ink-muted"
      >
        Player history will appear once connected to 5metrics.
      </div>

      <div
        v-if="hoveredPoint"
        class="pointer-events-none absolute top-0 -translate-x-1/2 bg-surface-raised border border-border-strong rounded-lg px-2.5 py-1 text-[11.5px] font-mono tabular-nums text-ink whitespace-nowrap shadow-lg"
        :style="{ left: `${tipLeftPx}px` }"
      >
        {{ fmtTime24(hoveredPoint.t) }} · {{ nf(hoveredPoint.n) }} players
      </div>
    </div>

    <div class="relative h-4 text-[11px] font-mono text-ink-muted">
      <span
        v-for="label in chartData?.labels ?? []"
        :key="label.key"
        class="absolute top-0 whitespace-nowrap"
        :class="{
          '-translate-x-1/2': label.align === 'center',
          '-translate-x-full': label.align === 'right',
        }"
        :style="{ left: `${label.leftPct}%` }"
      >
        {{ label.text }}
      </span>
    </div>
  </section>
</template>
