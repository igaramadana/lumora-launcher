<script setup lang="ts">
import { computed } from 'vue'
import type { GraphicsInfo } from '@/types/launcher'
import { fmtBytes } from '@/utils/formatters'
import AppleSwitch from '@/components/ui/AppleSwitch.vue'

interface Props {
  info: GraphicsInfo
  busy: boolean
  message: string
  messageKind: '' | 'ok' | 'err'
}

interface Emits {
  applyPreset: [preset: 'fps' | 'balanced' | 'high' | 'restore']
  toggleMod: [name: string, enable: boolean]
  openModsFolder: [path: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const PRESETS: ReadonlyArray<{
  id: 'fps' | 'balanced' | 'high'
  title: string
  desc: string
}> = [
  {
    id: 'fps',
    title: 'Performance',
    desc: 'Minimal shadows, grass, MSAA, and PostFX for stable FPS in crowded areas.',
  },
  {
    id: 'balanced',
    title: 'Balanced',
    desc: 'Medium textures and shadows for crisp visuals with modest VRAM usage.',
  },
  {
    id: 'high',
    title: 'High Fidelity',
    desc: 'High draw distance and visual quality for mid-to-high-end GPUs.',
  },
]

const msgClass = computed(() =>
  props.messageKind === 'err'
    ? 'text-bad'
    : props.messageKind === 'ok'
      ? 'text-good'
      : 'text-ink-secondary',
)
</script>

<template>
  <div class="flex flex-col gap-5 flex-1 min-h-0 overflow-auto">
    <!-- GTA V Graphics Presets -->
    <div class="flex flex-col gap-3">
      <div class="flex items-center justify-between gap-3">
        <div>
          <h2 class="text-[16px] font-semibold text-ink">GTA V Graphics Presets</h2>
          <p class="text-[12.5px] text-ink-muted mt-0.5">
            Updates <code class="font-mono text-ink-secondary">GTA V\settings.xml</code> with an automatic
            <code class="font-mono text-ink-secondary">.lumorabak</code> backup.
          </p>
        </div>
        <button
          v-if="props.info.hasBackup"
          type="button"
          class="btn-secondary h-8 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
          :disabled="props.busy"
          @click="emit('applyPreset', 'restore')"
        >
          Restore Original
        </button>
      </div>

      <div v-if="!props.info.settingsExists" class="text-[12px] text-warn">
        GTA V settings.xml was not found. Launch GTA V or FiveM once to generate it.
      </div>

      <div class="grid grid-cols-3 gap-3">
        <button
          v-for="p in PRESETS"
          :key="p.id"
          type="button"
          class="text-left p-4 rounded-xl border transition-colors cursor-pointer disabled:opacity-45"
          :class="
            props.info.detectedPreset === p.id
              ? 'bg-accent-soft border-accent/45'
              : 'apple-inset hover:bg-white/[0.05]'
          "
          :disabled="props.busy || !props.info.settingsExists || props.info.running"
          @click="emit('applyPreset', p.id)"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="text-[13.5px] font-semibold text-ink">{{ p.title }}</span>
            <span
              v-if="props.info.detectedPreset === p.id"
              class="px-2 py-0.5 rounded-full bg-accent text-white text-[11px] font-semibold"
            >
              Active
            </span>
          </div>
          <p class="text-[12px] text-ink-muted mt-1.5 leading-relaxed">{{ p.desc }}</p>
        </button>
      </div>
    </div>

    <!-- FiveM Mods Folder Toggle -->
    <div class="pt-4 border-t border-border flex flex-col gap-3 flex-1 min-h-0">
      <div class="flex items-center justify-between gap-3">
        <div>
          <h3 class="text-[15px] font-semibold text-ink">FiveM Mod Manager</h3>
          <p class="text-[12.5px] text-ink-muted mt-0.5">
            Toggle sound packs, minimaps, or visual <code class="font-mono text-ink-secondary">.rpf</code> files without moving them manually.
          </p>
        </div>
        <button
          v-if="props.info.modsDir"
          type="button"
          class="btn-secondary h-8 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
          @click="emit('openModsFolder', props.info.modsDir)"
        >
          Open Mods Folder…
        </button>
      </div>

      <div
        v-if="props.info.mods.length > 0"
        class="apple-inset rounded-xl divide-y divide-border overflow-auto max-h-[168px]"
      >
        <div
          v-for="mod in props.info.mods"
          :key="mod.name"
          class="px-4 py-2.5 flex items-center justify-between gap-3 text-[12.5px]"
        >
          <div class="min-w-0">
            <span
              class="font-mono font-medium block truncate"
              :class="mod.enabled ? 'text-ink' : 'text-ink-muted'"
            >
              {{ mod.name }}
            </span>
            <span class="text-[11.5px] font-mono text-ink-muted">{{ fmtBytes(mod.sizeBytes) }}</span>
          </div>
          <AppleSwitch
            :model-value="mod.enabled"
            :disabled="props.busy || props.info.running"
            :label="`Toggle ${mod.name}`"
            @update:model-value="(enable) => emit('toggleMod', mod.name, enable)"
          />
        </div>
      </div>

      <div v-else class="apple-inset py-6 text-center text-[12.5px] text-ink-muted rounded-xl">
        No <code class="font-mono text-ink-secondary">.rpf</code> files found in
        <code class="font-mono text-ink-secondary">FiveM.app\mods</code>.
      </div>
    </div>

    <p
      v-if="props.message"
      role="status"
      aria-live="polite"
      class="text-[12.5px] font-medium"
      :class="msgClass"
    >
      {{ props.message }}
    </p>
  </div>
</template>
