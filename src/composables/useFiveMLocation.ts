import { readonly, shallowRef } from 'vue'
import { isTauriRuntime, launcherApi } from '@/api/tauri'

export function useFiveMLocation() {
  const fivemPath = shallowRef('')
  const justSaved = shallowRef(false)
  let savedTimer: number | undefined

  async function refresh() {
    if (!isTauriRuntime()) return
    try {
      fivemPath.value = await launcherApi.locateFiveM()
    } catch {
      fivemPath.value = ''
    }
  }

  async function pick(): Promise<{ path: string; error?: string }> {
    if (!isTauriRuntime()) return { path: '' }
    try {
      const picked = await launcherApi.pickFiveM()
      if (picked) {
        fivemPath.value = picked
        justSaved.value = true
        window.clearTimeout(savedTimer)
        savedTimer = window.setTimeout(() => {
          justSaved.value = false
        }, 1500)
      }
      return { path: picked }
    } catch (err) {
      return { path: '', error: String(err) }
    }
  }

  return {
    fivemPath: readonly(fivemPath),
    justSaved: readonly(justSaved),
    refresh,
    pick,
  }
}
