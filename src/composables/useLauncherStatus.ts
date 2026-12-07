import { computed, onUnmounted, readonly, ref, shallowRef } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { LauncherStatus, ReleaseNotes, UpdateProgress } from '@/types/launcher'

const DEFAULT_STATUS: LauncherStatus = {
  state: 'checking',
  blocked: true,
  title: 'Checking for Updates',
  message: '',
  current: '1.0.0',
  latest: '',
  minimum: '',
  downloadUrl: '',
  selfUpdate: false,
}

export function useLauncherStatus(onUnlocked: () => void) {
  const status = ref<LauncherStatus>({ ...DEFAULT_STATUS })
  const popupOpen = shallowRef(false)
  const updating = shallowRef(false)
  const retrying = shallowRef(false)
  const showManualFallback = shallowRef(false)
  const errorOverride = shallowRef('')
  const updateProgress = ref<UpdateProgress | null>(null)
  const notes = ref<ReleaseNotes | null>(null)

  const notesCache = new Map<string, ReleaseNotes>()
  let started = false
  const unlisteners: UnlistenFn[] = []

  const blocked = computed(() => status.value.blocked)
  const showNewTag = computed(() => status.value.state === 'update')
  const showOverlay = computed(() => {
    if (updating.value) return true
    if (status.value.state === 'ok') return false
    if (status.value.state === 'update') return popupOpen.value
    return true
  })

  async function loadNotes(st: LauncherStatus) {
    if (!st.latest || (st.state !== 'update' && st.state !== 'force')) {
      notes.value = null
      return
    }
    const cached = notesCache.get(st.latest)
    if (cached) {
      notes.value = cached
      return
    }
    notes.value = null
    try {
      const res = await launcherApi.getReleaseNotes(st.latest)
      if (!res?.ok || !res.body.trim()) return
      notesCache.set(st.latest, res)
      if (status.value.latest === st.latest) {
        notes.value = res
      }
    } catch {
      // Release notes are optional
    }
  }

  function applyStatus(st: LauncherStatus) {
    status.value = st
    if (updating.value) return
    errorOverride.value = ''
    showManualFallback.value = false

    if (st.state === 'ok' || (st.state === 'update' && !popupOpen.value)) {
      if (!started) {
        started = true
        onUnlocked()
      }
      return
    }
    void loadNotes(st)
  }

  async function init() {
    if (!isTauriRuntime()) {
      applyStatus({ ...DEFAULT_STATUS, state: 'ok', blocked: false, title: '' })
      return
    }
    unlisteners.push(await launcherApi.onLauncherStatus(applyStatus))
    unlisteners.push(
      await launcherApi.onUpdateProgress((p) => {
        if (p.state === 'error') {
          updating.value = false
          updateProgress.value = null
          errorOverride.value = p.error || 'Update failed.'
          showManualFallback.value = true
          return
        }
        updateProgress.value = p
      }),
    )
    applyStatus(await launcherApi.getStatus())
  }

  function openUpdatePopup() {
    if (status.value.state !== 'update') return
    popupOpen.value = true
    void loadNotes(status.value)
  }

  function closeUpdatePopup() {
    popupOpen.value = false
    if (!started && !status.value.blocked) {
      started = true
      onUnlocked()
    }
  }

  async function retryCheck() {
    retrying.value = true
    try {
      applyStatus(await launcherApi.checkStatus())
    } finally {
      retrying.value = false
    }
  }

  async function startUpdate() {
    if (!status.value.selfUpdate) {
      if (status.value.downloadUrl) {
        await launcherApi.openUrl(status.value.downloadUrl)
      }
      return
    }
    try {
      await launcherApi.startUpdate()
      updating.value = true
      errorOverride.value = ''
      showManualFallback.value = false
      updateProgress.value = { state: 'downloading', done: 0, total: 0, speed: 0 }
    } catch (err) {
      updating.value = false
      errorOverride.value = String(err)
      showManualFallback.value = true
    }
  }

  function openManualDownload() {
    if (status.value.downloadUrl) {
      void launcherApi.openUrl(status.value.downloadUrl)
    }
  }

  onUnmounted(() => {
    unlisteners.forEach((fn) => fn())
  })

  return {
    status: readonly(status),
    blocked,
    showNewTag,
    showOverlay,
    updating: readonly(updating),
    retrying: readonly(retrying),
    showManualFallback: readonly(showManualFallback),
    errorOverride: readonly(errorOverride),
    updateProgress: readonly(updateProgress),
    notes: readonly(notes),
    init,
    openUpdatePopup,
    closeUpdatePopup,
    retryCheck,
    startUpdate,
    openManualDownload,
  }
}
