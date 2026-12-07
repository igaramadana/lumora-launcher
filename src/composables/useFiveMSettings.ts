import { readonly, ref, shallowRef } from 'vue'
import { isTauriRuntime, launcherApi } from '@/api/tauri'
import type { GraphicsInfo, Keybind, KeybindPreset, RpcStatus, ServerBind } from '@/types/launcher'

export interface EditableKeybind extends Keybind {
  _id: number
  dirty: boolean
}

export interface EditableServerBind extends ServerBind {
  _id: number
  initialMapper: string
  initialKey: string
}

const EMPTY_GRAPHICS: GraphicsInfo = {
  settingsPath: '',
  settingsExists: false,
  detectedPreset: 'unknown',
  hasBackup: false,
  running: false,
  modsDir: '',
  mods: [],
}

const EMPTY_RPC: RpcStatus = {
  enabled: true,
  connected: false,
  clientId: '',
  stateText: 'Disabled',
}

let rowSeq = 1

export function useFiveMSettings() {
  // ---- Nickname ----
  const nickname = shallowRef('')
  const keptNick = shallowRef('')
  const nickMessage = shallowRef('')
  const nickMessageKind = shallowRef<'' | 'ok' | 'err'>('')
  const nickBusy = shallowRef(false)

  // ---- Global Keybinds + Presets ----
  const globalBinds = ref<EditableKeybind[]>([])
  const keybindPresets = ref<KeybindPreset[]>([])
  const bindMessage = shallowRef('')
  const bindMessageKind = shallowRef<'' | 'ok' | 'err'>('')
  const bindBusy = shallowRef(false)

  // ---- Server Keybinds ----
  const serverBinds = ref<EditableServerBind[]>([])
  const serverMessage = shallowRef('')
  const serverMessageKind = shallowRef<'' | 'ok' | 'err'>('')
  const serverBusy = shallowRef(false)
  const serverLoading = shallowRef(false)
  const serverHasError = shallowRef(false)

  // ---- Graphics & Mods ----
  const graphics = ref<GraphicsInfo>({ ...EMPTY_GRAPHICS })
  const graphicsBusy = shallowRef(false)
  const graphicsMessage = shallowRef('')
  const graphicsMessageKind = shallowRef<'' | 'ok' | 'err'>('')

  // ---- Discord RPC ----
  const rpc = ref<RpcStatus>({ ...EMPTY_RPC })
  const rpcBusy = shallowRef(false)
  const rpcMessage = shallowRef('')

  async function loadNickname() {
    if (!isTauriRuntime()) return
    try {
      const r = await launcherApi.getNickname()
      nickname.value = r.value || ''
      keptNick.value = r.kept || ''
      if (r.error) {
        nickMessage.value = r.error
        nickMessageKind.value = 'err'
      } else if (r.running) {
        nickMessage.value = 'FiveM is currently running. Quit FiveM before saving changes.'
        nickMessageKind.value = ''
      } else {
        nickMessage.value = ''
        nickMessageKind.value = ''
      }
    } catch (err) {
      nickMessage.value = String(err)
      nickMessageKind.value = 'err'
    }
  }

  async function saveNickname(value: string) {
    nickBusy.value = true
    try {
      const r = await launcherApi.setNickname(value)
      nickMessage.value = r.msg
      nickMessageKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) nickname.value = value.trim()
    } catch (err) {
      nickMessage.value = String(err)
      nickMessageKind.value = 'err'
    } finally {
      nickBusy.value = false
    }
  }

  async function keepNickname(value: string) {
    nickBusy.value = true
    try {
      const r = await launcherApi.keepNickname(value)
      nickMessage.value = r.msg
      nickMessageKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) {
        const clean = value.trim()
        nickname.value = clean
        keptNick.value = clean
      }
    } catch (err) {
      nickMessage.value = String(err)
      nickMessageKind.value = 'err'
    } finally {
      nickBusy.value = false
    }
  }

  async function removeKeptNickname() {
    nickBusy.value = true
    try {
      const r = await launcherApi.removeKeptNickname()
      nickMessage.value = r.msg
      nickMessageKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) keptNick.value = ''
    } catch (err) {
      nickMessage.value = String(err)
      nickMessageKind.value = 'err'
    } finally {
      nickBusy.value = false
    }
  }

  async function loadGlobalKeybinds(keepMsg?: string) {
    if (!isTauriRuntime()) return
    try {
      const [r, presets] = await Promise.all([
        launcherApi.getKeybinds(),
        launcherApi.getKeybindPresets(),
      ])
      globalBinds.value = (r.items || []).map((b) => ({
        ...b,
        _id: rowSeq++,
        dirty: false,
      }))
      keybindPresets.value = presets || []
      if (keepMsg) {
        bindMessage.value = keepMsg
        bindMessageKind.value = 'ok'
      } else if (r.error) {
        bindMessage.value = r.error
        bindMessageKind.value = 'err'
      } else if (!r.exists) {
        bindMessage.value = 'fivem.cfg does not exist yet. It will be created when you save.'
        bindMessageKind.value = ''
      } else if (r.running) {
        bindMessage.value = 'FiveM is currently running. Quit FiveM before saving changes.'
        bindMessageKind.value = ''
      } else {
        bindMessage.value = ''
        bindMessageKind.value = ''
      }
    } catch (err) {
      bindMessage.value = String(err)
      bindMessageKind.value = 'err'
    }
  }

  function addGlobalKeybind(): number {
    const id = rowSeq++
    globalBinds.value = [
      ...globalBinds.value,
      { _id: id, mapper: 'KEYBOARD', key: '', command: '', disabled: false, dirty: true },
    ]
    return id
  }

  function updateGlobalKeybind(
    id: number,
    patch: Partial<Pick<EditableKeybind, 'mapper' | 'key' | 'command' | 'disabled'>>,
  ) {
    globalBinds.value = globalBinds.value.map((item) =>
      item._id === id ? { ...item, ...patch, dirty: true } : item,
    )
  }

  function removeGlobalKeybind(id: number) {
    globalBinds.value = globalBinds.value.filter((item) => item._id !== id)
  }

  function setBindMessage(msg: string, kind: '' | 'ok' | 'err' = '') {
    bindMessage.value = msg
    bindMessageKind.value = kind
  }

  async function saveGlobalKeybinds() {
    bindBusy.value = true
    try {
      const payload: Keybind[] = globalBinds.value.map(({ mapper, key, command, disabled }) => ({
        mapper,
        key,
        command,
        disabled,
      }))
      const r = await launcherApi.saveKeybinds(payload)
      if (r.ok) {
        await loadGlobalKeybinds(r.msg)
      } else {
        bindMessage.value = r.msg
        bindMessageKind.value = 'err'
      }
    } catch (err) {
      bindMessage.value = String(err)
      bindMessageKind.value = 'err'
    } finally {
      bindBusy.value = false
    }
  }

  async function savePreset(name: string) {
    if (!isTauriRuntime()) return
    bindBusy.value = true
    try {
      const payload: Keybind[] = globalBinds.value.map(({ mapper, key, command, disabled }) => ({
        mapper,
        key,
        command,
        disabled,
      }))
      const r = await launcherApi.saveKeybindPreset(name, payload)
      bindMessage.value = r.msg
      bindMessageKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) {
        keybindPresets.value = await launcherApi.getKeybindPresets()
      }
    } finally {
      bindBusy.value = false
    }
  }

  function applyPreset(name: string) {
    const preset = keybindPresets.value.find((p) => p.name === name)
    if (!preset) return
    globalBinds.value = preset.binds.map((b) => ({
      ...b,
      _id: rowSeq++,
      dirty: true,
    }))
    bindMessage.value = `Loaded preset "${preset.name}". Click "Save Keybinds" to write changes to fivem.cfg.`
    bindMessageKind.value = ''
  }

  async function deletePreset(name: string) {
    if (!isTauriRuntime()) return
    bindBusy.value = true
    try {
      const r = await launcherApi.deleteKeybindPreset(name)
      bindMessage.value = r.msg
      bindMessageKind.value = r.ok ? 'ok' : 'err'
      keybindPresets.value = await launcherApi.getKeybindPresets()
    } finally {
      bindBusy.value = false
    }
  }

  async function loadServerKeybinds() {
    if (!isTauriRuntime()) return
    serverLoading.value = true
    serverHasError.value = false
    serverBinds.value = []
    try {
      const r = await launcherApi.getServerKeybinds()
      serverBinds.value = (r.items || []).map((b) => ({
        ...b,
        _id: rowSeq++,
        initialMapper: b.mapper,
        initialKey: b.key,
      }))
      if (r.error) {
        serverHasError.value = true
        serverMessage.value = r.error
        serverMessageKind.value = 'err'
      } else if (r.running) {
        serverMessage.value = 'FiveM is currently running. Quit FiveM before saving changes.'
        serverMessageKind.value = ''
      } else {
        serverMessage.value = ''
        serverMessageKind.value = ''
      }
    } catch (err) {
      serverHasError.value = true
      serverMessage.value = String(err)
      serverMessageKind.value = 'err'
    } finally {
      serverLoading.value = false
    }
  }

  function updateServerKeybind(id: number, patch: Partial<Pick<ServerBind, 'mapper' | 'key'>>) {
    serverBinds.value = serverBinds.value.map((item) =>
      item._id === id ? { ...item, ...patch } : item,
    )
  }

  function setServerMessage(msg: string, kind: '' | 'ok' | 'err' = '') {
    serverMessage.value = msg
    serverMessageKind.value = kind
  }

  async function saveServerKeybinds() {
    serverBusy.value = true
    try {
      const payload: ServerBind[] = serverBinds.value.map(({ resource, mapper, key, command }) => ({
        resource,
        mapper,
        key,
        command,
      }))
      const r = await launcherApi.saveServerKeybinds(payload)
      if (r.ok) {
        await loadServerKeybinds()
      }
      serverMessage.value = r.msg
      serverMessageKind.value = r.ok ? 'ok' : 'err'
    } catch (err) {
      serverMessage.value = String(err)
      serverMessageKind.value = 'err'
    } finally {
      serverBusy.value = false
    }
  }

  async function loadGraphics() {
    if (!isTauriRuntime()) return
    try {
      graphics.value = await launcherApi.getGraphicsInfo()
    } catch (err) {
      graphicsMessage.value = String(err)
      graphicsMessageKind.value = 'err'
    }
  }

  async function applyGraphics(preset: 'fps' | 'balanced' | 'high' | 'restore') {
    if (!isTauriRuntime()) return
    graphicsBusy.value = true
    try {
      const r = await launcherApi.applyGraphicsPreset(preset)
      graphicsMessage.value = r.msg
      graphicsMessageKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) await loadGraphics()
    } finally {
      graphicsBusy.value = false
    }
  }

  async function toggleMod(name: string, enable: boolean) {
    if (!isTauriRuntime()) return
    graphicsBusy.value = true
    try {
      const r = await launcherApi.toggleMod(name, enable)
      graphicsMessage.value = r.msg
      graphicsMessageKind.value = r.ok ? 'ok' : 'err'
      if (r.ok) await loadGraphics()
    } finally {
      graphicsBusy.value = false
    }
  }

  async function loadRpc() {
    if (!isTauriRuntime()) return
    try {
      rpc.value = await launcherApi.getRpcStatus()
    } catch {
      // keep last known rpc
    }
  }

  async function saveRpc(enabled: boolean, clientId: string) {
    if (!isTauriRuntime()) return
    rpcBusy.value = true
    try {
      rpc.value = await launcherApi.setRpcConfig(enabled, clientId)
      rpcMessage.value = rpc.value.connected
        ? 'Connected to Discord Rich Presence.'
        : rpc.value.note || (enabled ? 'RPC settings saved.' : 'Discord RPC disabled.')
    } finally {
      rpcBusy.value = false
    }
  }

  async function loadAll() {
    await Promise.all([
      loadNickname(),
      loadGlobalKeybinds(),
      loadServerKeybinds(),
      loadGraphics(),
      loadRpc(),
    ])
  }

  return {
    nickname: readonly(nickname),
    keptNick: readonly(keptNick),
    nickMessage: readonly(nickMessage),
    nickMessageKind: readonly(nickMessageKind),
    nickBusy: readonly(nickBusy),
    globalBinds: readonly(globalBinds),
    keybindPresets: readonly(keybindPresets),
    bindMessage: readonly(bindMessage),
    bindMessageKind: readonly(bindMessageKind),
    bindBusy: readonly(bindBusy),
    serverBinds: readonly(serverBinds),
    serverMessage: readonly(serverMessage),
    serverMessageKind: readonly(serverMessageKind),
    serverBusy: readonly(serverBusy),
    serverLoading: readonly(serverLoading),
    serverHasError: readonly(serverHasError),
    graphics: readonly(graphics),
    graphicsBusy: readonly(graphicsBusy),
    graphicsMessage: readonly(graphicsMessage),
    graphicsMessageKind: readonly(graphicsMessageKind),
    rpc: readonly(rpc),
    rpcBusy: readonly(rpcBusy),
    rpcMessage: readonly(rpcMessage),
    loadAll,
    saveNickname,
    keepNickname,
    removeKeptNickname,
    loadGlobalKeybinds,
    addGlobalKeybind,
    updateGlobalKeybind,
    removeGlobalKeybind,
    setBindMessage,
    saveGlobalKeybinds,
    savePreset,
    applyPreset,
    deletePreset,
    loadServerKeybinds,
    updateServerKeybind,
    setServerMessage,
    saveServerKeybinds,
    loadGraphics,
    applyGraphics,
    toggleMod,
    loadRpc,
    saveRpc,
  }
}
