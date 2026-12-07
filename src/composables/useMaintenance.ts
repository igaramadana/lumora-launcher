import { readonly, ref, shallowRef } from 'vue'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { CleanerScan, DiagnosticsReport } from '@/types/launcher'

const EMPTY_SCAN: CleanerScan = {
  ok: false,
  fivemReady: false,
  running: false,
  targets: [],
  totalBytes: 0,
}

const EMPTY_DIAG: DiagnosticsReport = {
  ok: false,
  system: {
    os: '-',
    cpuCores: 0,
    ramTotalGb: 0,
    ramAvailGb: 0,
    fivemDir: '',
    crashDumpCount: 0,
    latestCrashMs: 0,
    latestLogFile: '',
  },
  findings: [],
  logExcerpt: '',
  ticketText: '',
}

export function useMaintenance() {
  const scan = ref<CleanerScan>({ ...EMPTY_SCAN })
  const scanLoading = shallowRef(false)
  const cleaning = shallowRef(false)
  const cleanMsg = shallowRef('')
  const cleanMsgKind = shallowRef<'' | 'ok' | 'err'>('')

  const diagnostics = ref<DiagnosticsReport>({ ...EMPTY_DIAG })
  const diagLoading = shallowRef(false)
  const copied = shallowRef(false)

  async function refreshCleaner() {
    if (!isTauriRuntime()) return
    scanLoading.value = true
    try {
      scan.value = await launcherApi.scanCacheCleaner()
    } catch (err) {
      cleanMsg.value = String(err)
      cleanMsgKind.value = 'err'
    } finally {
      scanLoading.value = false
    }
  }

  async function cleanTargets(ids: string[]) {
    if (!isTauriRuntime() || cleaning.value) return
    cleaning.value = true
    cleanMsg.value = ''
    try {
      const r = await launcherApi.cleanFiveMCache(ids)
      cleanMsg.value = r.msg
      cleanMsgKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) await refreshCleaner()
    } catch (err) {
      cleanMsg.value = String(err)
      cleanMsgKind.value = 'err'
    } finally {
      cleaning.value = false
    }
  }

  async function refreshDiagnostics() {
    if (!isTauriRuntime()) return
    diagLoading.value = true
    try {
      diagnostics.value = await launcherApi.getDiagnostics()
    } finally {
      diagLoading.value = false
    }
  }

  async function copyTicketDiagnostics() {
    const text = diagnostics.value.ticketText
    if (!text) return
    try {
      await navigator.clipboard.writeText(text)
      copied.value = true
      window.setTimeout(() => {
        copied.value = false
      }, 2000)
    } catch {
      // Fallback ignored if clipboard blocked
    }
  }

  return {
    scan: readonly(scan),
    scanLoading: readonly(scanLoading),
    cleaning: readonly(cleaning),
    cleanMsg: readonly(cleanMsg),
    cleanMsgKind: readonly(cleanMsgKind),
    diagnostics: readonly(diagnostics),
    diagLoading: readonly(diagLoading),
    copied: readonly(copied),
    refreshCleaner,
    cleanTargets,
    refreshDiagnostics,
    copyTicketDiagnostics,
  }
}
