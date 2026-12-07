export interface Gate {
  id: string
  name: string
  host: string
  port: number
}

export interface DiscordLink {
  name: string
  url: string
}

export interface Setting {
  key: string
  value: string
}

export interface Keybind {
  mapper: string
  key: string
  command: string
  disabled: boolean
}

export interface KeybindPreset {
  name: string
  binds: readonly Keybind[]
}

export interface SavedDiscordUser {
  id: string
  username: string
  globalName: string
  avatar: string
}

export interface ServerBind {
  resource: string
  mapper: string
  key: string
  command: string
}

export interface Config {
  discords: DiscordLink[]
  downloadDir: string
  fivemDir: string
  cacheUrl: string
  metricsId: string
  fivemSettings: Setting[]
  gates: Gate[]
  disabledBinds: Keybind[]
  keybindPresets: KeybindPreset[]
  keptNick: string
  rpcEnabled: boolean
  rpcClientId: string
  discordClientId: string
  accountApiUrl: string
  discordUser?: SavedDiscordUser | null
}

export interface PlayerInfo {
  ok: boolean
  players: number
  max: number
  name: string
  error?: string
}

export interface ConnectResult {
  ok: boolean
  msg: string
}

export interface PreflightStatus {
  fivemReady: boolean
  fivemRunning: boolean
  discordRunning: boolean
  steamRunning: boolean
  freeDiskBytes: number
  fivemPath: string
}

export interface KillResult {
  ok: boolean
  killed: number
  msg: string
}

export interface NetResult {
  gate: string
  host: string
  ok: boolean
  sent: number
  recv: number
  loss: number
  min: number
  avg: number
  max: number
  jitter: number
  rating: string
  level: number
  error?: string
}

export interface NetProgress {
  gate: string
  i: number
  n: number
  ms: number
  udpLost: boolean
  avg: number
  min: number
  max: number
  jitter: number
  loss: number
  ok: number
}

export interface SparkBar {
  id: number
  heightPct: number
  tone: 'ok' | 'mid' | 'hi' | 'lost'
}

export interface GateLiveState {
  statusLabel: string
  level: number | null
  ok: boolean
  avg: number | null
  jitter: number | null
  loss: number | null
  min: number | null
  max: number | null
  error: string
  bars: readonly SparkBar[]
}

export interface MetricPoint {
  t: number
  n: number
}

export interface Metrics {
  ok: boolean
  players: number
  avg: number
  peak: number
  min: number
  rank: number
  series: readonly MetricPoint[]
  updated: number
  error?: string
}

export interface DiscordInfo {
  name: string
  url: string
  ok: boolean
  members: number
  online: number
  icon: string
}

export interface CacheInfo {
  ok: boolean
  binVersion: string
  exeVersion: string
  binUrl: string
  exeUrl: string
  size: number
  updated: number
  dir: string
  fivem: string
  target: string
  error?: string
}

export interface DlProgress {
  state: 'idle' | 'downloading' | 'paused' | 'done' | 'error'
  downloaded: number
  total: number
  percent: number
  speed: number
  eta: number
  path: string
  message?: string
}

export interface ExtractResult {
  ok: boolean
  msg: string
  target: string
}

export interface CleanTarget {
  id: string
  label: string
  description: string
  path: string
  sizeBytes: number
  fileCount: number
  recommended: boolean
  caution: boolean
}

export interface CleanerScan {
  ok: boolean
  fivemReady: boolean
  running: boolean
  targets: readonly CleanTarget[]
  totalBytes: number
  error?: string
}

export interface CleanResult {
  ok: boolean
  freedBytes: number
  deletedFiles: number
  msg: string
}

export interface CrashFinding {
  severity: 'high' | 'medium' | 'info'
  title: string
  detail: string
  advice: string
}

export interface SystemSummary {
  os: string
  cpuCores: number
  ramTotalGb: number
  ramAvailGb: number
  fivemDir: string
  crashDumpCount: number
  latestCrashMs: number
  latestLogFile: string
}

export interface DiagnosticsReport {
  ok: boolean
  system: SystemSummary
  findings: readonly CrashFinding[]
  logExcerpt: string
  ticketText: string
  error?: string
}

export interface ModItem {
  name: string
  enabled: boolean
  sizeBytes: number
}

export interface GraphicsInfo {
  settingsPath: string
  settingsExists: boolean
  detectedPreset: 'fps' | 'balanced' | 'high' | 'custom' | 'unknown'
  hasBackup: boolean
  running: boolean
  modsDir: string
  mods: readonly ModItem[]
}

export interface NewsItem {
  id: string
  tag: string
  date: string
  title: string
  summary: string
}

export interface ServerFeed {
  ok: boolean
  restartSchedule: readonly string[]
  news: readonly NewsItem[]
  source: string
}

export interface RpcStatus {
  enabled: boolean
  connected: boolean
  clientId: string
  stateText: string
  note?: string
}

export interface WatchState {
  watching: boolean
  autoConnect: boolean
  gateId: string
  lastMessage: string
}

export interface CharacterCard {
  name: string
  job: string
  grade: string
  citizenId: string
}

export interface AccountProfile {
  oauthConfigured: boolean
  apiConfigured: boolean
  loggedIn: boolean
  user: SavedDiscordUser | null
  whitelistStatus: string
  whitelistLabel: string
  queuePosition: number | null
  character: CharacterCard | null
  note?: string
}

export interface NicknameInfo {
  ok: boolean
  value: string
  source: string
  path: string
  cfgValue: string
  exists: boolean
  running: boolean
  kept: string
  error?: string
}

export interface SettingsResult {
  ok: boolean
  msg: string
}

export interface KeybindList {
  ok: boolean
  items: Keybind[]
  path: string
  exists: boolean
  running: boolean
  error?: string
}

export interface ServerKeybindList {
  ok: boolean
  items: ServerBind[]
  running: boolean
  error?: string
}

export type LauncherStateKind =
  | 'checking'
  | 'ok'
  | 'update'
  | 'force'
  | 'maintenance'
  | 'disabled'
  | 'offline'

export interface LauncherStatus {
  state: LauncherStateKind
  blocked: boolean
  title: string
  message: string
  current: string
  latest: string
  minimum: string
  downloadUrl: string
  selfUpdate: boolean
}

export interface UpdateProgress {
  state: 'downloading' | 'verifying' | 'applying' | 'restarting' | 'error'
  done: number
  total: number
  speed: number
  error?: string
}

export interface ReleaseNotes {
  ok: boolean
  tag: string
  title: string
  body: string
  url: string
  published: number
}

export type ActiveTab = 'gate' | 'community' | 'cache' | 'settings'
