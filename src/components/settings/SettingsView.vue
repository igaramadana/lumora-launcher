<script setup lang="ts">
import { shallowRef, watch } from 'vue'
import type { EditableKeybind, EditableServerBind } from '@/composables/useFiveMSettings'
import type { GraphicsInfo, KeybindPreset, RpcStatus } from '@/types/launcher'
import NicknameSection from './NicknameSection.vue'
import GlobalKeybindsSection from './GlobalKeybindsSection.vue'
import ServerKeybindsSection from './ServerKeybindsSection.vue'
import GraphicsModsSection from './GraphicsModsSection.vue'
import RpcSection from './RpcSection.vue'

type SettingsSubTab = 'nickname' | 'global' | 'server' | 'graphics' | 'rpc'
const STORAGE_KEY = 'lumora.settings.pane'

interface Props {
  nickname: string
  keptNick: string
  nickMessage: string
  nickMessageKind: '' | 'ok' | 'err'
  nickBusy: boolean
  globalBinds: readonly EditableKeybind[]
  keybindPresets: readonly KeybindPreset[]
  bindMessage: string
  bindMessageKind: '' | 'ok' | 'err'
  bindBusy: boolean
  serverBinds: readonly EditableServerBind[]
  serverLoading: boolean
  serverHasError: boolean
  serverMessage: string
  serverMessageKind: '' | 'ok' | 'err'
  serverBusy: boolean
  graphics: GraphicsInfo
  graphicsBusy: boolean
  graphicsMessage: string
  graphicsMessageKind: '' | 'ok' | 'err'
  rpc: RpcStatus
  rpcBusy: boolean
  rpcMessage: string
}

interface Emits {
  saveNickname: [value: string]
  resetNickname: []
  keepNickname: [value: string]
  unkeepNickname: []
  addGlobalBind: []
  updateGlobalBind: [
    id: number,
    patch: Partial<Pick<EditableKeybind, 'mapper' | 'key' | 'command' | 'disabled'>>,
  ]
  removeGlobalBind: [id: number]
  saveGlobalBinds: []
  reloadGlobalBinds: []
  savePreset: [name: string]
  applyPreset: [name: string]
  deletePreset: [name: string]
  globalBindError: [msg: string]
  updateServerBind: [id: number, patch: { mapper?: string; key?: string }]
  saveServerBinds: []
  reloadServerBinds: []
  serverBindError: [msg: string]
  applyGraphics: [preset: 'fps' | 'balanced' | 'high' | 'restore']
  toggleMod: [name: string, enable: boolean]
  openModsFolder: [path: string]
  saveRpc: [enabled: boolean, clientId: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

function loadSavedPane(): SettingsSubTab {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEY)
    if (
      saved === 'nickname' ||
      saved === 'global' ||
      saved === 'server' ||
      saved === 'graphics' ||
      saved === 'rpc'
    ) {
      return saved
    }
  } catch {
    // Ignore storage access errors
  }
  return 'nickname'
}

const subTab = shallowRef<SettingsSubTab>(loadSavedPane())

watch(subTab, (val) => {
  try {
    window.localStorage.setItem(STORAGE_KEY, val)
  } catch {
    // Ignore storage access errors
  }
})
</script>

<template>
  <section class="h-full flex flex-col gap-4">
    <div class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="text-[24px] font-semibold tracking-[-0.025em] text-ink leading-tight">
          Settings
        </h1>
        <p class="text-[13px] text-ink-muted mt-0.5">
          Manage your FiveM nickname, keybind profiles, GTA V graphics, mods, and Discord Rich Presence.
        </p>
      </div>

      <!-- Fixed Apple Segmented Control (settings.md › Desktop) -->
      <div
        role="tablist"
        aria-label="Settings panes"
        class="glass-segmented inline-flex flex-wrap items-center p-[3px] rounded-[10px] gap-0.5 shrink-0"
      >
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'nickname'"
          class="h-7 px-2.5 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'nickname'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="subTab = 'nickname'"
        >
          Nickname
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'global'"
          class="h-7 px-2.5 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'global'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="subTab = 'global'"
        >
          Global ({{ props.globalBinds.length }})
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'server'"
          class="h-7 px-2.5 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'server'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="subTab = 'server'"
        >
          Lumora ({{ props.serverBinds.length }})
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'graphics'"
          class="h-7 px-2.5 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'graphics'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="subTab = 'graphics'"
        >
          Graphics & Mods
        </button>
        <button
          type="button"
          role="tab"
          :aria-selected="subTab === 'rpc'"
          class="h-7 px-2.5 rounded-[7px] text-[12px] font-medium transition-colors cursor-pointer"
          :class="
            subTab === 'rpc'
              ? 'bg-white/[0.13] text-ink shadow-[0_1px_2px_rgba(0,0,0,0.3)]'
              : 'text-ink-muted hover:text-ink'
          "
          @click="subTab = 'rpc'"
        >
          Discord RPC
        </button>
      </div>
    </div>

    <div class="apple-card flex-1 min-h-0 rounded-2xl p-6 flex flex-col">
      <NicknameSection
        v-show="subTab === 'nickname'"
        :nickname="props.nickname"
        :kept-nick="props.keptNick"
        :message="props.nickMessage"
        :message-kind="props.nickMessageKind"
        :busy="props.nickBusy"
        @save="emit('saveNickname', $event)"
        @reset="emit('resetNickname')"
        @keep="emit('keepNickname', $event)"
        @unkeep="emit('unkeepNickname')"
      />

      <GlobalKeybindsSection
        v-show="subTab === 'global'"
        :items="props.globalBinds"
        :presets="props.keybindPresets"
        :message="props.bindMessage"
        :message-kind="props.bindMessageKind"
        :busy="props.bindBusy"
        @add="emit('addGlobalBind')"
        @update="(id, patch) => emit('updateGlobalBind', id, patch)"
        @remove="emit('removeGlobalBind', $event)"
        @save="emit('saveGlobalBinds')"
        @reload="emit('reloadGlobalBinds')"
        @save-preset="emit('savePreset', $event)"
        @apply-preset="emit('applyPreset', $event)"
        @delete-preset="emit('deletePreset', $event)"
        @error-msg="emit('globalBindError', $event)"
      />

      <ServerKeybindsSection
        v-show="subTab === 'server'"
        :items="props.serverBinds"
        :loading="props.serverLoading"
        :has-error="props.serverHasError"
        :message="props.serverMessage"
        :message-kind="props.serverMessageKind"
        :busy="props.serverBusy"
        @update="(id, patch) => emit('updateServerBind', id, patch)"
        @save="emit('saveServerBinds')"
        @reload="emit('reloadServerBinds')"
        @error-msg="emit('serverBindError', $event)"
      />

      <GraphicsModsSection
        v-show="subTab === 'graphics'"
        :info="props.graphics"
        :busy="props.graphicsBusy"
        :message="props.graphicsMessage"
        :message-kind="props.graphicsMessageKind"
        @apply-preset="emit('applyGraphics', $event)"
        @toggle-mod="(name, enable) => emit('toggleMod', name, enable)"
        @open-mods-folder="emit('openModsFolder', $event)"
      />

      <RpcSection
        v-show="subTab === 'rpc'"
        :rpc="props.rpc"
        :busy="props.rpcBusy"
        :message="props.rpcMessage"
        @save="(en, cid) => emit('saveRpc', en, cid)"
      />
    </div>
  </section>
</template>
