<script setup lang="ts">
import lumoraLogoViolet from '@/assets/logo_lumora_violet.svg'
import type { ActiveTab, DiscordInfo } from '@/types/launcher'
import { nf } from '@/utils/formatters'

interface Props {
  activeTab: ActiveTab
  blocked: boolean
  discords: readonly DiscordInfo[]
}

interface Emits {
  selectTab: [tab: ActiveTab]
  openUrl: [url: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const NAV_ITEMS: ReadonlyArray<{ id: ActiveTab; label: string; shortcut: string }> = [
  { id: 'gate', label: 'Play', shortcut: 'Ctrl+1' },
  { id: 'community', label: 'Community', shortcut: 'Ctrl+2' },
  { id: 'cache', label: 'Maintenance', shortcut: 'Ctrl+3' },
  { id: 'settings', label: 'Settings', shortcut: 'Ctrl+,' },
]
</script>

<template>
  <aside
    aria-label="Primary navigation"
    class="glass-sidebar w-[224px] shrink-0 m-3 mr-0 rounded-2xl flex flex-col p-3 gap-5 overflow-y-auto"
  >
    <!-- Brand lockup (restrained, single occurrence in app) -->
    <div class="px-2 pt-2 pb-1 flex flex-col items-center gap-1.5">
      <img
        :src="lumoraLogoViolet"
        alt="Lumora Roleplay"
        class="w-full max-w-[146px] h-auto object-contain select-none"
      />
      <span class="text-[11px] font-medium tracking-[0.14em] uppercase text-ink-muted">
        Roleplay
      </span>
    </div>

    <!-- Primary Source List -->
    <nav aria-label="Main sections" class="flex flex-col gap-0.5">
      <span class="px-2.5 pb-1 text-[11px] font-semibold text-ink-muted">
        Launcher
      </span>
      <button
        v-for="item in NAV_ITEMS"
        :key="item.id"
        type="button"
        :aria-current="props.activeTab === item.id ? 'page' : undefined"
        :disabled="props.blocked"
        :title="`${item.label} (${item.shortcut})`"
        class="group w-full h-9 px-2.5 rounded-[10px] flex items-center justify-between gap-2.5 text-[13.5px] font-medium transition-colors cursor-pointer disabled:opacity-45"
        :class="
          props.activeTab === item.id
            ? 'bg-white/[0.11] text-ink shadow-[inset_0_1px_0_rgba(255,255,255,0.08)]'
            : 'text-ink-secondary hover:text-ink hover:bg-white/[0.05]'
        "
        @click="emit('selectTab', item.id)"
      >
        <span class="flex items-center gap-2.5 min-w-0">
          <!-- Play / Server Gate -->
          <svg
            v-if="item.id === 'gate'"
            class="w-[17px] h-[17px] shrink-0 transition-colors"
            :class="props.activeTab === item.id ? 'text-accent-text' : 'text-ink-muted group-hover:text-ink-secondary'"
            viewBox="0 0 24 24"
            fill="currentColor"
            aria-hidden="true"
          >
            <path d="M6.5 4.8c0-1.15 1.25-1.86 2.24-1.27l11.2 6.7c.96.57.96 1.97 0 2.54l-11.2 6.7c-.99.59-2.24-.12-2.24-1.27V4.8Z" />
          </svg>
          <!-- Community -->
          <svg
            v-else-if="item.id === 'community'"
            class="w-[17px] h-[17px] shrink-0 transition-colors"
            :class="props.activeTab === item.id ? 'text-accent-text' : 'text-ink-muted group-hover:text-ink-secondary'"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 0 1-2 2Zm0 0a2 2 0 0 1-2-2v-9c0-1.1.9-2 2-2h2" />
            <path d="M18 14h-8M15 18h-5M10 6h8v4h-8V6Z" />
          </svg>
          <!-- Maintenance -->
          <svg
            v-else-if="item.id === 'cache'"
            class="w-[17px] h-[17px] shrink-0 transition-colors"
            :class="props.activeTab === item.id ? 'text-accent-text' : 'text-ink-muted group-hover:text-ink-secondary'"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z" />
          </svg>
          <!-- Settings -->
          <svg
            v-else
            class="w-[17px] h-[17px] shrink-0 transition-colors"
            :class="props.activeTab === item.id ? 'text-accent-text' : 'text-ink-muted group-hover:text-ink-secondary'"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
          </svg>
          <span class="truncate">{{ item.label }}</span>
        </span>
      </button>
    </nav>

    <!-- Secondary Links section (directly below nav, never pinned to bottom edge) -->
    <div v-if="props.discords.length > 0" class="flex flex-col gap-1 pt-2 border-t border-border">
      <span class="px-2.5 pb-1 text-[11px] font-semibold text-ink-muted">
        Discord Servers
      </span>
      <button
        v-for="d in props.discords"
        :key="d.url"
        type="button"
        class="w-full px-2.5 py-2 rounded-[10px] hover:bg-white/[0.06] flex items-center gap-2.5 text-left transition-colors cursor-pointer"
        :title="`Join ${d.name} on Discord`"
        @click="emit('openUrl', d.url)"
      >
        <img
          v-if="d.icon"
          :src="d.icon"
          :alt="d.name"
          class="w-6 h-6 rounded-full object-cover shrink-0 bg-surface-inset"
        />
        <span
          v-else
          class="w-6 h-6 rounded-full bg-white/[0.08] text-accent-text flex items-center justify-center shrink-0"
          aria-hidden="true"
        >
          <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor">
            <path
              d="M20.317 4.37a19.79 19.79 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028c.462-.63.874-1.295 1.226-1.994.021-.041.001-.09-.041-.106a13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.028z"
            />
          </svg>
        </span>
        <div class="min-w-0 flex flex-col">
          <span class="text-[12.5px] font-medium text-ink truncate leading-tight">
            {{ d.name }}
          </span>
          <span v-if="d.ok" class="text-[11px] text-ink-muted font-mono tabular-nums truncate">
            {{ nf(d.online) }} online
          </span>
        </div>
      </button>
    </div>
  </aside>
</template>
