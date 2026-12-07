import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type {
  AccountProfile,
  CacheInfo,
  CleanerScan,
  CleanResult,
  Config,
  ConnectResult,
  DiagnosticsReport,
  DiscordInfo,
  DlProgress,
  ExtractResult,
  GraphicsInfo,
  Keybind,
  KeybindList,
  KeybindPreset,
  KillResult,
  LauncherStatus,
  Metrics,
  NetProgress,
  NetResult,
  NicknameInfo,
  PlayerInfo,
  PreflightStatus,
  ReleaseNotes,
  RpcStatus,
  ServerBind,
  ServerFeed,
  ServerKeybindList,
  SettingsResult,
  UpdateProgress,
  WatchState,
} from '@/types/launcher'

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export const launcherApi = {
  minimise: () => invoke<void>('minimise'),
  quit: () => invoke<void>('quit'),
  setHeight: (h: number) => invoke<void>('set_height', { h }),

  getConfig: () => invoke<Config>('get_config'),
  openUrl: (url: string) => invoke<void>('open_url', { url }),
  openFolder: (path: string) => invoke<void>('open_folder', { path }),

  getPreflight: () => invoke<PreflightStatus>('get_preflight'),
  killFiveM: () => invoke<KillResult>('kill_fivem'),

  getPlayers: () => invoke<PlayerInfo>('get_players'),
  testGate: (gateId: string) => invoke<NetResult>('test_gate', { gateId }),
  getMetrics: () => invoke<Metrics>('get_metrics'),
  getDiscords: () => invoke<DiscordInfo[]>('get_discords'),

  locateFiveM: () => invoke<string>('locate_fivem'),
  pickFiveM: () => invoke<string>('pick_fivem'),
  connect: (gateId: string) => invoke<ConnectResult>('connect', { gateId }),

  getCacheInfo: () => invoke<CacheInfo>('get_cache_info'),
  getDownloadState: () => invoke<DlProgress>('get_download_state'),
  pickDownloadDir: () => invoke<string>('pick_download_dir'),
  startDownload: () => invoke<void>('start_download'),
  pauseDownload: () => invoke<void>('pause_download'),
  extractCache: () => invoke<ExtractResult>('extract_cache'),

  scanCacheCleaner: () => invoke<CleanerScan>('scan_cache_cleaner'),
  cleanFiveMCache: (ids: string[]) => invoke<CleanResult>('clean_fivem_cache', { ids }),
  getDiagnostics: () => invoke<DiagnosticsReport>('get_diagnostics'),

  getNickname: () => invoke<NicknameInfo>('get_nickname'),
  setNickname: (name: string) => invoke<SettingsResult>('set_nickname', { name }),
  keepNickname: (name: string) => invoke<SettingsResult>('keep_nickname_cmd', { name }),
  removeKeptNickname: () => invoke<SettingsResult>('remove_kept_nickname_cmd'),

  getKeybinds: () => invoke<KeybindList>('get_keybinds'),
  saveKeybinds: (items: Keybind[]) => invoke<SettingsResult>('save_keybinds', { items }),
  getKeybindPresets: () => invoke<KeybindPreset[]>('get_keybind_presets'),
  saveKeybindPreset: (name: string, binds: Keybind[]) =>
    invoke<SettingsResult>('save_keybind_preset', { name, binds }),
  deleteKeybindPreset: (name: string) =>
    invoke<SettingsResult>('delete_keybind_preset', { name }),

  getServerKeybinds: () => invoke<ServerKeybindList>('get_server_keybinds_cmd'),
  saveServerKeybinds: (items: ServerBind[]) =>
    invoke<SettingsResult>('save_server_keybinds_cmd', { items }),

  getGraphicsInfo: () => invoke<GraphicsInfo>('get_graphics_info_cmd'),
  applyGraphicsPreset: (preset: string) =>
    invoke<SettingsResult>('apply_graphics_preset_cmd', { preset }),
  toggleMod: (name: string, enable: boolean) =>
    invoke<SettingsResult>('toggle_mod_cmd', { name, enable }),

  getServerFeed: () => invoke<ServerFeed>('get_server_feed'),
  getRpcStatus: () => invoke<RpcStatus>('get_rpc_status'),
  setRpcConfig: (enabled: boolean, clientId: string) =>
    invoke<RpcStatus>('set_rpc_config', { enabled, clientId }),

  getWatchState: () => invoke<WatchState>('get_watch_state'),
  setWatchState: (watching: boolean, autoConnect: boolean, gateId: string) =>
    invoke<WatchState>('set_watch_state', { watching, autoConnect, gateId }),
  testToast: () => invoke<SettingsResult>('test_toast_notification'),

  getAccountProfile: () => invoke<AccountProfile>('get_account_profile'),
  setAccountEndpoints: (discordClientId: string, accountApiUrl: string) =>
    invoke<SettingsResult>('set_account_endpoints', { discordClientId, accountApiUrl }),
  loginDiscord: () => invoke<AccountProfile>('login_discord_cmd'),
  logoutDiscord: () => invoke<AccountProfile>('logout_discord_cmd'),

  getStatus: () => invoke<LauncherStatus>('get_status'),
  checkStatus: () => invoke<LauncherStatus>('check_status'),
  getReleaseNotes: (version: string) =>
    invoke<ReleaseNotes>('get_release_notes_cmd', { version }),
  startUpdate: () => invoke<void>('start_update'),

  onNetProgress: (cb: (p: NetProgress) => void): Promise<UnlistenFn> =>
    listen<NetProgress>('net:progress', (e) => cb(e.payload)),
  onCacheProgress: (cb: (p: DlProgress) => void): Promise<UnlistenFn> =>
    listen<DlProgress>('cache:progress', (e) => cb(e.payload)),
  onLauncherStatus: (cb: (st: LauncherStatus) => void): Promise<UnlistenFn> =>
    listen<LauncherStatus>('launcher:status', (e) => cb(e.payload)),
  onUpdateProgress: (cb: (p: UpdateProgress) => void): Promise<UnlistenFn> =>
    listen<UpdateProgress>('update:progress', (e) => cb(e.payload)),
  onWatchTriggered: (cb: (ws: WatchState) => void): Promise<UnlistenFn> =>
    listen<WatchState>('watch:triggered', (e) => cb(e.payload)),
  onConnectStatus: (cb: (res: ConnectResult) => void): Promise<UnlistenFn> =>
    listen<ConnectResult>('connect:status', (e) => cb(e.payload)),
}
