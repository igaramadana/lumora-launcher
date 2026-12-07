import { computed, onUnmounted, readonly, ref, shallowRef } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { CacheInfo, DlProgress } from '@/types/launcher'

const EMPTY_CACHE: CacheInfo = {
  ok: false,
  binVersion: '',
  exeVersion: '',
  binUrl: '',
  exeUrl: '',
  size: 0,
  updated: 0,
  dir: '',
  fivem: '',
  target: '',
}

const IDLE_PROGRESS: DlProgress = {
  state: 'idle',
  downloaded: 0,
  total: 0,
  percent: 0,
  speed: 0,
  eta: -1,
  path: '',
}

export function useCacheDownloader() {
  const info = ref<CacheInfo>({ ...EMPTY_CACHE })
  const progress = ref<DlProgress>({ ...IDLE_PROGRESS })
  const message = shallowRef('')
  const messageKind = shallowRef<'' | 'ok' | 'err'>('')
  const extracting = shallowRef(false)

  let unlisten: UnlistenFn | null = null

  const totalSize = computed(() => progress.value.total || info.value.size || 0)
  const isDownloading = computed(() => progress.value.state === 'downloading')
  const isDone = computed(() => progress.value.state === 'done')
  const downloadLabel = computed(() =>
    progress.value.state === 'paused' || progress.value.state === 'error'
      ? 'Resume Download'
      : 'Download Cache',
  )

  function applyProgress(p: DlProgress) {
    progress.value = p
    if (p.state === 'error') {
      message.value = p.message || 'Download failed.'
      messageKind.value = 'err'
    } else if (p.state === 'done') {
      message.value = 'Download complete. Click "Extract to FiveM" to continue.'
      messageKind.value = 'ok'
    } else {
      message.value = p.message || ''
      messageKind.value = ''
    }
  }

  async function initListener() {
    if (isTauriRuntime() && !unlisten) {
      unlisten = await launcherApi.onCacheProgress(applyProgress)
    }
  }

  async function load() {
    if (!isTauriRuntime()) return
    await initListener()
    try {
      const res = await launcherApi.getCacheInfo()
      info.value = res
      if (!res.ok && res.error) {
        message.value = `Unable to reach CDN: ${res.error}`
        messageKind.value = 'err'
      }
      applyProgress(await launcherApi.getDownloadState())
    } catch (err) {
      message.value = String(err)
      messageKind.value = 'err'
    }
  }

  async function start() {
    message.value = ''
    messageKind.value = ''
    try {
      await launcherApi.startDownload()
    } catch (err) {
      message.value = String(err)
      messageKind.value = 'err'
    }
  }

  async function pause() {
    await launcherApi.pauseDownload()
  }

  async function pickDownloadDir() {
    try {
      const picked = await launcherApi.pickDownloadDir()
      if (picked) await load()
    } catch (err) {
      message.value = String(err)
      messageKind.value = 'err'
    }
  }

  async function openDir() {
    if (info.value.dir) {
      await launcherApi.openFolder(info.value.dir)
    }
  }

  async function extract() {
    extracting.value = true
    message.value = 'Preparing installer…'
    messageKind.value = ''
    try {
      const res = await launcherApi.extractCache()
      message.value = res.msg
      messageKind.value = res.ok ? 'ok' : 'err'
    } catch (err) {
      message.value = String(err)
      messageKind.value = 'err'
    } finally {
      extracting.value = false
    }
  }

  onUnmounted(() => {
    unlisten?.()
  })

  return {
    info: readonly(info),
    progress: readonly(progress),
    message: readonly(message),
    messageKind: readonly(messageKind),
    extracting: readonly(extracting),
    totalSize,
    isDownloading,
    isDone,
    downloadLabel,
    load,
    start,
    pause,
    pickDownloadDir,
    openDir,
    extract,
  }
}
