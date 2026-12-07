import { onUnmounted, readonly, ref, shallowRef } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type {
  Config,
  DiscordInfo,
  Gate,
  GateLiveState,
  Metrics,
  NetProgress,
  NetResult,
  PlayerInfo,
} from '@/types/launcher'

function emptyGateState(): GateLiveState {
  return {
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
}

export function useGates() {
  const gates = ref<Gate[]>([])
  const gateStates = ref<Record<string, GateLiveState>>({})
  const testingAll = shallowRef(false)
  const connecting = shallowRef(false)
  const connectStatus = shallowRef('')

  const playerInfo = ref<PlayerInfo>({ ok: false, players: 0, max: 0, name: '' })
  const metrics = ref<Metrics>({
    ok: false,
    players: 0,
    avg: 0,
    peak: 0,
    min: 0,
    rank: 0,
    series: [],
    updated: 0,
  })
  const discords = ref<DiscordInfo[]>([])

  const timers: number[] = []
  let unlistenNet: UnlistenFn | null = null

  function setConfig(cfg: Config) {
    gates.value = cfg.gates
    const next: Record<string, GateLiveState> = {}
    for (const g of cfg.gates) {
      next[g.id] = gateStates.value[g.id] ?? emptyGateState()
    }
    gateStates.value = next
  }

  function handleNetProgress(p: NetProgress) {
    const cur = gateStates.value[p.gate] ?? emptyGateState()
    const isLost = p.ms < 0 || p.udpLost
    const tone = isLost ? 'lost' : p.ms < 50 ? 'ok' : p.ms < 100 ? 'mid' : 'hi'
    const heightPct = isLost ? 100 : Math.max(8, Math.min(100, p.ms))

    gateStates.value = {
      ...gateStates.value,
      [p.gate]: {
        ...cur,
        statusLabel: `Measuring ${p.i}/${p.n}`,
        level: null,
        ok: p.ok > 0,
        avg: p.ok > 0 ? p.avg : cur.avg,
        jitter: p.ok > 0 ? p.jitter : cur.jitter,
        min: p.ok > 0 ? p.min : cur.min,
        max: p.ok > 0 ? p.max : cur.max,
        loss: p.loss,
        bars: [...cur.bars, { id: p.i, heightPct, tone }],
      },
    }
  }

  function applyResult(id: string, r: NetResult) {
    const cur = gateStates.value[id] ?? emptyGateState()
    gateStates.value = {
      ...gateStates.value,
      [id]: {
        ...cur,
        statusLabel: r.rating || 'Failed',
        level: r.level ?? 0,
        ok: r.ok,
        avg: r.ok ? r.avg : null,
        jitter: r.ok ? r.jitter : null,
        loss: r.ok ? r.loss : null,
        min: r.ok ? r.min : null,
        max: r.ok ? r.max : null,
        error: r.error || '',
      },
    }
  }

  async function runAllTests() {
    if (testingAll.value || !isTauriRuntime()) return
    testingAll.value = true

    const queued: Record<string, GateLiveState> = {}
    for (const g of gates.value) {
      queued[g.id] = { ...emptyGateState(), statusLabel: 'Queued…' }
    }
    gateStates.value = queued

    try {
      for (const g of gates.value) {
        gateStates.value = {
          ...gateStates.value,
          [g.id]: { ...emptyGateState(), statusLabel: 'Measuring…' },
        }
        const res = await launcherApi.testGate(g.id)
        applyResult(g.id, res)
      }
    } finally {
      testingAll.value = false
    }
  }

  async function connectGate(gateId: string) {
    if (connecting.value || !isTauriRuntime()) return
    connecting.value = true
    try {
      const res = await launcherApi.connect(gateId)
      connectStatus.value = res.msg
    } catch (err) {
      connectStatus.value = String(err)
    } finally {
      connecting.value = false
    }
  }

  async function refreshPlayers() {
    if (!isTauriRuntime()) return
    try {
      playerInfo.value = await launcherApi.getPlayers()
    } catch {
      playerInfo.value = { ok: false, players: 0, max: 0, name: '' }
    }
  }

  async function refreshMetrics() {
    if (!isTauriRuntime()) return
    try {
      const m = await launcherApi.getMetrics()
      if (m.ok) metrics.value = m
    } catch {
      // Keep last known metrics
    }
  }

  async function refreshDiscords() {
    if (!isTauriRuntime()) return
    try {
      discords.value = await launcherApi.getDiscords()
    } catch {
      // Keep last known discords
    }
  }

  async function startPolling() {
    if (isTauriRuntime() && !unlistenNet) {
      unlistenNet = await launcherApi.onNetProgress(handleNetProgress)
    }
    void runAllTests()
    void refreshPlayers()
    void refreshMetrics()
    void refreshDiscords()

    timers.push(window.setInterval(() => void refreshPlayers(), 15_000))
    timers.push(window.setInterval(() => void refreshMetrics(), 120_000))
    timers.push(window.setInterval(() => void refreshDiscords(), 300_000))
  }

  function setConnectStatus(msg: string) {
    connectStatus.value = msg
  }

  onUnmounted(() => {
    timers.forEach((id) => window.clearInterval(id))
    unlistenNet?.()
  })

  return {
    gates: readonly(gates),
    gateStates: readonly(gateStates),
    testingAll: readonly(testingAll),
    connecting: readonly(connecting),
    connectStatus: readonly(connectStatus),
    playerInfo: readonly(playerInfo),
    metrics: readonly(metrics),
    discords: readonly(discords),
    setConfig,
    startPolling,
    runAllTests,
    connectGate,
    setConnectStatus,
  }
}
