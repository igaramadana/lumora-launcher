<script setup lang="ts">
import { onMounted, onUnmounted, shallowRef } from 'vue'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { ActiveTab } from '@/types/launcher'
import { useLauncherStatus } from '@/composables/useLauncherStatus'
import { useFiveMLocation } from '@/composables/useFiveMLocation'
import { useGates } from '@/composables/useGates'
import { usePreflightAndWatch } from '@/composables/usePreflightAndWatch'
import { useCommunity } from '@/composables/useCommunity'
import { useCacheDownloader } from '@/composables/useCacheDownloader'
import { useMaintenance } from '@/composables/useMaintenance'
import { useFiveMSettings } from '@/composables/useFiveMSettings'
import TitleBar from '@/components/layout/TitleBar.vue'
import SideRail from '@/components/layout/SideRail.vue'
import GateView from '@/components/gate/GateView.vue'
import CommunityView from '@/components/community/CommunityView.vue'
import CacheView from '@/components/cache/CacheView.vue'
import SettingsView from '@/components/settings/SettingsView.vue'
import StatusOverlay from '@/components/overlay/StatusOverlay.vue'

const REPO_URL = 'https://github.com/lumora-rp/Lumora-Launcher'

const activeTab = shallowRef<ActiveTab>('gate')
const sidebarOpen = shallowRef(true)

const fivem = useFiveMLocation()
const gates = useGates()
const preflightWatch = usePreflightAndWatch((msg) => gates.setConnectStatus(msg))
const community = useCommunity()
const cache = useCacheDownloader()
const maintenance = useMaintenance()
const settings = useFiveMSettings()

const launcher = useLauncherStatus(() => {
  void fivem.refresh()
  void gates.startPolling()
  void preflightWatch.start()
  void community.loadFeed()
})

function switchTab(tab: ActiveTab) {
  if (launcher.blocked.value) return
  activeTab.value = tab
  if (tab === 'community') void community.loadAll()
  if (tab === 'cache') void cache.load()
  if (tab === 'settings') void settings.loadAll()
}

function handleGlobalShortcut(e: KeyboardEvent) {
  if (launcher.blocked.value) return
  const target = e.target as HTMLElement | null
  if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return

  const key = e.key.toLowerCase()
  if (key === '1') {
    e.preventDefault()
    switchTab('gate')
  } else if (key === '2') {
    e.preventDefault()
    switchTab('community')
  } else if (key === '3') {
    e.preventDefault()
    switchTab('cache')
  } else if (key === '4' || key === ',') {
    e.preventDefault()
    switchTab('settings')
  } else if (key === 'b') {
    e.preventDefault()
    sidebarOpen.value = !sidebarOpen.value
  }
}

async function handlePickFiveM() {
  const { path, error } = await fivem.pick()
  if (error) {
    gates.setConnectStatus(error)
    return
  }
  if (path) {
    void preflightWatch.refreshPreflight()
    if (activeTab.value === 'cache') {
      await Promise.all([cache.load(), maintenance.refreshCleaner()])
    }
  }
}

async function handleKillFiveM() {
  const msg = await preflightWatch.killFiveM()
  if (msg) gates.setConnectStatus(msg)
  if (activeTab.value === 'cache') {
    await maintenance.refreshCleaner()
  }
}

function openExternal(url: string) {
  if (isTauriRuntime()) {
    void launcherApi.openUrl(url)
  } else {
    window.open(url, '_blank', 'noopener,noreferrer')
  }
}

function openFolderPath(path: string) {
  if (isTauriRuntime() && path) {
    void launcherApi.openFolder(path)
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleGlobalShortcut)
  if (isTauriRuntime()) {
    const cfg = await launcherApi.getConfig()
    gates.setConfig(cfg)
  } else {
    gates.setConfig({
      discords: [
        { name: 'Lumora Roleplay', url: 'https://discord.gg/lumorarp' },
        { name: 'Lumora Community', url: 'https://discord.gg/lumoracommunity' },
      ],
      downloadDir: '',
      fivemDir: '',
      cacheUrl: '',
      metricsId: 'zjovk4d',
      fivemSettings: [],
      gates: [{ id: 'main', name: 'Main Gate', host: '151.243.226.89', port: 30120 }],
      disabledBinds: [],
      keybindPresets: [],
      keptNick: '',
      rpcEnabled: true,
      rpcClientId: '',
      discordClientId: '',
      accountApiUrl: '',
    })
  }
  await launcher.init()
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleGlobalShortcut)
})
</script>

<template>
  <div class="lumora-canvas-ambient h-screen flex flex-col border border-white/[0.08] overflow-hidden">
    <TitleBar
      :active-tab="activeTab"
      :sidebar-open="sidebarOpen"
      :version="launcher.status.value.current"
      :show-new-tag="launcher.showNewTag.value"
      :latest-version="launcher.status.value.latest"
      :player-info="gates.playerInfo.value"
      :fivem-path="fivem.fivemPath.value"
      :fivem-just-saved="fivem.justSaved.value"
      @toggle-sidebar="sidebarOpen = !sidebarOpen"
      @open-repo="openExternal(REPO_URL)"
      @open-update-popup="launcher.openUpdatePopup"
      @pick-fivem="handlePickFiveM"
      @minimise="isTauriRuntime() && launcherApi.minimise()"
      @quit="isTauriRuntime() && launcherApi.quit()"
    />

    <div class="flex flex-1 min-h-0">
      <SideRail
        v-if="sidebarOpen"
        :active-tab="activeTab"
        :blocked="launcher.blocked.value"
        :discords="gates.discords.value"
        @select-tab="switchTab"
        @open-url="openExternal"
      />

      <main class="flex-1 min-w-0 min-h-0 px-6 py-5 overflow-hidden">
        <GateView
          v-show="activeTab === 'gate'"
          :gates="gates.gates.value"
          :gate-states="gates.gateStates.value"
          :testing-all="gates.testingAll.value"
          :connecting="gates.connecting.value"
          :connect-status="gates.connectStatus.value || preflightWatch.actionMsg.value"
          :metrics="gates.metrics.value"
          :preflight="preflightWatch.preflight.value"
          :killing="preflightWatch.killing.value"
          :watch-state="preflightWatch.watchState.value"
          @retest="gates.runAllTests"
          @connect="gates.connectGate"
          @kill-fivem="handleKillFiveM"
          @toggle-watch="(w, ac) => preflightWatch.toggleWatch(w, ac)"
          @test-toast="preflightWatch.sendTestToast"
        />

        <CommunityView
          v-show="activeTab === 'community'"
          :feed="community.feed.value"
          :feed-loading="community.feedLoading.value"
          :profile="community.profile.value"
          :discord-client-id="community.discordClientId.value"
          :account-api-url="community.accountApiUrl.value"
          :auth-busy="community.authBusy.value"
          :account-msg="community.accountMsg.value"
          :account-msg-kind="community.accountMsgKind.value"
          @reload-feed="community.loadAll"
          @save-endpoints="community.saveEndpoints"
          @login-discord="community.loginDiscord"
          @logout-discord="community.logoutDiscord"
        />

        <CacheView
          v-show="activeTab === 'cache'"
          :info="cache.info.value"
          :progress="cache.progress.value"
          :total-size="cache.totalSize.value"
          :is-downloading="cache.isDownloading.value"
          :is-done="cache.isDone.value"
          :download-label="cache.downloadLabel.value"
          :extracting="cache.extracting.value"
          :message="cache.message.value"
          :message-kind="cache.messageKind.value"
          :cleaner-scan="maintenance.scan.value"
          :cleaner-loading="maintenance.scanLoading.value"
          :cleaning="maintenance.cleaning.value"
          :killing="preflightWatch.killing.value"
          :clean-msg="maintenance.cleanMsg.value"
          :clean-msg-kind="maintenance.cleanMsgKind.value"
          :diagnostics="maintenance.diagnostics.value"
          :diag-loading="maintenance.diagLoading.value"
          :copied="maintenance.copied.value"
          @pick-dir="cache.pickDownloadDir"
          @pick-fivem="handlePickFiveM"
          @start="cache.start"
          @pause="cache.pause"
          @extract="cache.extract"
          @open-dir="cache.openDir"
          @rescan-cleaner="maintenance.refreshCleaner"
          @clean-cache="maintenance.cleanTargets"
          @kill-fivem="handleKillFiveM"
          @refresh-diagnostics="maintenance.refreshDiagnostics"
          @copy-ticket="maintenance.copyTicketDiagnostics"
        />

        <SettingsView
          v-show="activeTab === 'settings'"
          :nickname="settings.nickname.value"
          :kept-nick="settings.keptNick.value"
          :nick-message="settings.nickMessage.value"
          :nick-message-kind="settings.nickMessageKind.value"
          :nick-busy="settings.nickBusy.value"
          :global-binds="settings.globalBinds.value"
          :keybind-presets="settings.keybindPresets.value"
          :bind-message="settings.bindMessage.value"
          :bind-message-kind="settings.bindMessageKind.value"
          :bind-busy="settings.bindBusy.value"
          :server-binds="settings.serverBinds.value"
          :server-loading="settings.serverLoading.value"
          :server-has-error="settings.serverHasError.value"
          :server-message="settings.serverMessage.value"
          :server-message-kind="settings.serverMessageKind.value"
          :server-busy="settings.serverBusy.value"
          :graphics="settings.graphics.value"
          :graphics-busy="settings.graphicsBusy.value"
          :graphics-message="settings.graphicsMessage.value"
          :graphics-message-kind="settings.graphicsMessageKind.value"
          :rpc="settings.rpc.value"
          :rpc-busy="settings.rpcBusy.value"
          :rpc-message="settings.rpcMessage.value"
          @save-nickname="settings.saveNickname"
          @reset-nickname="settings.saveNickname('')"
          @keep-nickname="settings.keepNickname"
          @unkeep-nickname="settings.removeKeptNickname"
          @add-global-bind="settings.addGlobalKeybind"
          @update-global-bind="settings.updateGlobalKeybind"
          @remove-global-bind="settings.removeGlobalKeybind"
          @save-global-binds="settings.saveGlobalKeybinds"
          @reload-global-binds="settings.loadGlobalKeybinds()"
          @save-preset="settings.savePreset"
          @apply-preset="settings.applyPreset"
          @delete-preset="settings.deletePreset"
          @global-bind-error="(msg) => settings.setBindMessage(msg, msg ? 'err' : '')"
          @update-server-bind="settings.updateServerKeybind"
          @save-server-binds="settings.saveServerKeybinds"
          @reload-server-binds="settings.loadServerKeybinds"
          @server-bind-error="(msg) => settings.setServerMessage(msg, msg ? 'err' : '')"
          @apply-graphics="settings.applyGraphics"
          @toggle-mod="settings.toggleMod"
          @open-mods-folder="openFolderPath"
          @save-rpc="settings.saveRpc"
        />
      </main>
    </div>

    <StatusOverlay
      v-if="launcher.showOverlay.value"
      :status="launcher.status.value"
      :updating="launcher.updating.value"
      :retrying="launcher.retrying.value"
      :show-manual-fallback="launcher.showManualFallback.value"
      :error-override="launcher.errorOverride.value"
      :update-progress="launcher.updateProgress.value"
      :notes="launcher.notes.value"
      @start-update="launcher.startUpdate"
      @manual-download="launcher.openManualDownload"
      @close="launcher.closeUpdatePopup"
      @retry="launcher.retryCheck"
      @quit="isTauriRuntime() && launcherApi.quit()"
    />
  </div>
</template>
