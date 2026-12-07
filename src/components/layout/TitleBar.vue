<script setup lang="ts">
import { computed } from 'vue'
import type { ActiveTab, PlayerInfo } from '@/types/launcher'
import { nf, shortPath } from '@/utils/formatters'

interface Props {
  activeTab: ActiveTab
  sidebarOpen: boolean
  version: string
  showNewTag: boolean
  latestVersion: string
  playerInfo: PlayerInfo
  fivemPath: string
  fivemJustSaved: boolean
}

interface Emits {
  toggleSidebar: []
  openRepo: []
  openUpdatePopup: []
  pickFivem: []
  minimise: []
  quit: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const TAB_TITLES: Record<ActiveTab, string> = {
  gate: 'Play',
  community: 'Community',
  cache: 'Maintenance',
  settings: 'Settings',
}

const sectionTitle = computed(() => TAB_TITLES[props.activeTab] ?? 'Lumora Launcher')

const playersLabel = computed(() => {
  if (!props.playerInfo.ok) return 'Offline'
  if (props.playerInfo.max > 0) {
    return `${nf(props.playerInfo.players)} / ${nf(props.playerInfo.max)} Online`
  }
  return `${nf(props.playerInfo.players)} Online`
})

const fivemTooltip = computed(() =>
  props.fivemPath
    ? `FiveM folder: ${props.fivemPath} (Click to change)`
    : 'Locate your FiveM Application Data folder (FiveM.app)',
)

const fivemButtonText = computed(() => {
  if (props.fivemJustSaved) return 'FiveM Saved'
  if (props.fivemPath) return shortPath(props.fivemPath, 20)
  return 'Locate FiveM…'
})
</script>

<template>
  <header
    data-tauri-drag-region
    class="glass-toolbar h-11 shrink-0 px-3.5 flex items-center justify-between gap-3 z-20"
  >
    <!-- Leading: Sidebar toggle + Active pane title + Version -->
    <div data-tauri-drag-region class="flex items-center gap-2.5 min-w-0">
      <button
        type="button"
        aria-label="Toggle sidebar"
        :title="props.sidebarOpen ? 'Hide Sidebar (Ctrl+B)' : 'Show Sidebar (Ctrl+B)'"
        class="w-8 h-7 rounded-lg flex items-center justify-center text-ink-secondary hover:text-ink hover:bg-white/[0.08] transition-colors cursor-pointer"
        @click="emit('toggleSidebar')"
      >
        <svg
          class="w-[16px] h-[16px]"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.75"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
        >
          <rect x="3" y="4" width="18" height="16" rx="3" />
          <path d="M9 4v16" />
        </svg>
      </button>

      <div data-tauri-drag-region class="flex items-center gap-2 min-w-0">
        <span class="text-[13px] font-semibold text-ink tracking-tight truncate">
          {{ sectionTitle }}
        </span>
        <span class="text-white/15 select-none" aria-hidden="true">/</span>
        <button
          type="button"
          class="px-2 py-0.5 rounded-full bg-white/[0.06] hover:bg-white/[0.11] text-[11px] font-mono text-ink-muted hover:text-ink transition-colors cursor-pointer"
          title="Open Lumora Launcher repository on GitHub"
          @click="emit('openRepo')"
        >
          v{{ props.version }}
        </button>
        <button
          v-if="props.showNewTag"
          type="button"
          class="px-2.5 py-0.5 rounded-full bg-accent hover:bg-accent-hover text-white text-[11px] font-semibold transition-colors cursor-pointer"
          :title="`Version v${props.latestVersion} is available. Click to view release notes.`"
          @click="emit('openUpdatePopup')"
        >
          Update v{{ props.latestVersion }}
        </button>
      </div>
    </div>

    <!-- Trailing: Live Players + FiveM Path Control + Window Controls -->
    <div class="flex items-center gap-2 shrink-0">
      <div
        class="h-7 px-2.5 rounded-full bg-white/[0.05] border border-white/[0.08] flex items-center gap-1.5"
        title="Live Lumora Roleplay player count"
      >
        <span
          class="w-1.5 h-1.5 rounded-full shrink-0"
          :class="props.playerInfo.ok ? 'bg-good' : 'bg-ink-muted'"
          aria-hidden="true"
        />
        <span class="text-[11.5px] font-medium tabular-nums text-ink-secondary">
          {{ playersLabel }}
        </span>
      </div>

      <button
        type="button"
        class="h-7 px-2.5 rounded-full border text-[11.5px] font-medium flex items-center gap-1.5 transition-colors cursor-pointer"
        :class="
          props.fivemPath
            ? 'bg-white/[0.05] hover:bg-white/[0.1] border-white/[0.08] text-ink-secondary hover:text-ink'
            : 'bg-warn/12 hover:bg-warn/20 border-warn/30 text-warn'
        "
        :title="fivemTooltip"
        @click="emit('pickFivem')"
      >
        <span
          class="w-1.5 h-1.5 rounded-full shrink-0"
          :class="props.fivemPath ? 'bg-good' : 'bg-warn'"
          aria-hidden="true"
        />
        <span class="font-mono max-w-[140px] truncate">{{ fivemButtonText }}</span>
      </button>

      <div class="h-4 w-px bg-white/[0.09] mx-0.5" aria-hidden="true" />

      <div class="flex items-center gap-0.5">
        <button
          type="button"
          aria-label="Minimize window"
          title="Minimize"
          class="w-8 h-7 rounded-lg flex items-center justify-center text-ink-muted hover:text-ink hover:bg-white/[0.08] transition-colors cursor-pointer"
          @click="emit('minimise')"
        >
          <svg
            class="w-3.5 h-3.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            aria-hidden="true"
          >
            <path d="M5 12h14" stroke-linecap="round" />
          </svg>
        </button>
        <button
          type="button"
          aria-label="Close window"
          title="Close"
          class="w-8 h-7 rounded-lg flex items-center justify-center text-ink-muted hover:text-white hover:bg-bad/85 transition-colors cursor-pointer"
          @click="emit('quit')"
        >
          <svg
            class="w-3.5 h-3.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            aria-hidden="true"
          >
            <path d="M6 6l12 12M18 6L6 18" stroke-linecap="round" />
          </svg>
        </button>
      </div>
    </div>
  </header>
</template>
