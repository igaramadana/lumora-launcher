import { readonly, ref, shallowRef } from 'vue'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { AccountProfile, ServerFeed } from '@/types/launcher'

const EMPTY_FEED: ServerFeed = {
  ok: false,
  restartSchedule: ['06:00 WIB', '18:00 WIB'],
  news: [],
  source: '',
}

const EMPTY_PROFILE: AccountProfile = {
  oauthConfigured: false,
  apiConfigured: false,
  loggedIn: false,
  user: null,
  whitelistStatus: 'unconfigured',
  whitelistLabel: 'Not Connected',
  queuePosition: null,
  character: null,
}

export function useCommunity() {
  const feed = ref<ServerFeed>({ ...EMPTY_FEED })
  const feedLoading = shallowRef(false)

  const profile = ref<AccountProfile>({ ...EMPTY_PROFILE })
  const discordClientId = shallowRef('')
  const accountApiUrl = shallowRef('')
  const authBusy = shallowRef(false)
  const accountMsg = shallowRef('')
  const accountMsgKind = shallowRef<'' | 'ok' | 'err'>('')

  async function loadFeed() {
    if (!isTauriRuntime()) {
      feed.value = {
        ok: true,
        restartSchedule: ['06:00 WIB', '18:00 WIB'],
        news: [
          {
            id: 'launcher-v1',
            tag: 'Launcher',
            date: '2026-12-06',
            title: 'Lumora Launcher v1.0.0 is now live',
            summary:
              'Real-time latency telemetry, Smart Cache Cleaner, crash diagnostics, GTA V graphics presets, and FiveM keybind sync.',
          },
        ],
        source: 'preview',
      }
      return
    }
    feedLoading.value = true
    try {
      feed.value = await launcherApi.getServerFeed()
    } finally {
      feedLoading.value = false
    }
  }

  async function loadAccount() {
    if (!isTauriRuntime()) return
    try {
      const [cfg, prof] = await Promise.all([
        launcherApi.getConfig(),
        launcherApi.getAccountProfile(),
      ])
      discordClientId.value = cfg.discordClientId || ''
      accountApiUrl.value = cfg.accountApiUrl || ''
      profile.value = prof
    } catch (err) {
      accountMsg.value = String(err)
      accountMsgKind.value = 'err'
    }
  }

  async function saveEndpoints(clientId: string, apiUrl: string) {
    if (!isTauriRuntime()) return
    authBusy.value = true
    try {
      const r = await launcherApi.setAccountEndpoints(clientId, apiUrl)
      accountMsg.value = r.msg
      accountMsgKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) await loadAccount()
    } finally {
      authBusy.value = false
    }
  }

  async function loginDiscord() {
    if (!isTauriRuntime() || authBusy.value) return
    authBusy.value = true
    accountMsg.value = 'Opening browser for Discord authorization…'
    accountMsgKind.value = ''
    try {
      profile.value = await launcherApi.loginDiscord()
      accountMsg.value = 'Discord account connected.'
      accountMsgKind.value = 'ok'
    } catch (err) {
      accountMsg.value = String(err)
      accountMsgKind.value = 'err'
    } finally {
      authBusy.value = false
    }
  }

  async function logoutDiscord() {
    if (!isTauriRuntime() || authBusy.value) return
    authBusy.value = true
    try {
      profile.value = await launcherApi.logoutDiscord()
      accountMsg.value = 'Discord account disconnected.'
      accountMsgKind.value = ''
    } finally {
      authBusy.value = false
    }
  }

  async function loadAll() {
    await Promise.all([loadFeed(), loadAccount()])
  }

  return {
    feed: readonly(feed),
    feedLoading: readonly(feedLoading),
    profile: readonly(profile),
    discordClientId: readonly(discordClientId),
    accountApiUrl: readonly(accountApiUrl),
    authBusy: readonly(authBusy),
    accountMsg: readonly(accountMsg),
    accountMsgKind: readonly(accountMsgKind),
    loadFeed,
    loadAccount,
    loadAll,
    saveEndpoints,
    loginDiscord,
    logoutDiscord,
  }
}
