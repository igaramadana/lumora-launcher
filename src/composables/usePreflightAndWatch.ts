import { onUnmounted, readonly, ref, shallowRef } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { PreflightStatus, WatchState } from '@/types/launcher'

const EMPTY_PREFLIGHT: PreflightStatus = {
  fivemReady: false,
  fivemRunning: false,
  discordRunning: false,
  steamRunning: false,
  freeDiskBytes: 0,
  fivemPath: '',
}

const EMPTY_WATCH: WatchState = {
  watching: false,
  autoConnect: false,
  gateId: 'main',
  lastMessage: '',
}

export function usePreflightAndWatch(onAutoConnectMsg?: (msg: string) => void) {
  const preflight = ref<PreflightStatus>({ ...EMPTY_PREFLIGHT })
  const killing = shallowRef(false)
  const actionMsg = shallowRef('')

  const watchState = ref<WatchState>({ ...EMPTY_WATCH })
  const unlisteners: UnlistenFn[] = []
  let pollId: number | undefined

  async function refreshPreflight() {
    if (!isTauriRuntime()) return
    try {
      preflight.value = await launcherApi.getPreflight()
    } catch {
      // keep last known preflight
    }
  }

  async function killFiveM(): Promise<string> {
    if (!isTauriRuntime() || killing.value) return ''
    killing.value = true
    try {
      const r = await launcherApi.killFiveM()
      actionMsg.value = r.msg
      await refreshPreflight()
      return r.msg
    } finally {
      killing.value = false
    }
  }

  async function refreshWatch() {
    if (!isTauriRuntime()) return
    try {
      watchState.value = await launcherApi.getWatchState()
    } catch {
      // ignore
    }
  }

  async function toggleWatch(watching: boolean, autoConnect: boolean, gateId = 'main') {
    if (!isTauriRuntime()) {
      watchState.value = { watching, autoConnect, gateId, lastMessage: '' }
      return
    }
    watchState.value = await launcherApi.setWatchState(watching, autoConnect, gateId)
  }

  async function sendTestToast() {
    if (!isTauriRuntime()) return
    const r = await launcherApi.testToast()
    actionMsg.value = r.msg
  }

  async function start() {
    await Promise.all([refreshPreflight(), refreshWatch()])
    if (isTauriRuntime()) {
      unlisteners.push(
        await launcherApi.onWatchTriggered((ws) => {
          watchState.value = ws
          if (ws.lastMessage) actionMsg.value = ws.lastMessage
        }),
      )
      unlisteners.push(
        await launcherApi.onConnectStatus((res) => {
          onAutoConnectMsg?.(res.msg)
        }),
      )
      pollId = window.setInterval(() => void refreshPreflight(), 8_000)
    }
  }

  onUnmounted(() => {
    if (pollId) window.clearInterval(pollId)
    unlisteners.forEach((fn) => fn())
  })

  return {
    preflight: readonly(preflight),
    killing: readonly(killing),
    actionMsg: readonly(actionMsg),
    watchState: readonly(watchState),
    start,
    refreshPreflight,
    killFiveM,
    toggleWatch,
    sendTestToast,
  }
}
