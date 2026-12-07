<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { CleanerScan } from '@/types/launcher'
import { fmtBytes } from '@/utils/formatters'
import AppleSwitch from '@/components/ui/AppleSwitch.vue'

interface Props {
  scan: CleanerScan
  loading: boolean
  cleaning: boolean
  killing: boolean
  message: string
  messageKind: '' | 'ok' | 'err'
}

interface Emits {
  rescan: []
  clean: [ids: string[]]
  killFivem: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const selectedIds = ref<string[]>(['cache', 'server-cache', 'logs'])

watch(
  () => props.scan.targets,
  (targets) => {
    if (targets.length > 0 && selectedIds.value.length === 0) {
      selectedIds.value = targets.filter((t) => t.recommended).map((t) => t.id)
    }
  },
)

function setTarget(id: string, checked: boolean) {
  if (checked) {
    if (!selectedIds.value.includes(id)) {
      selectedIds.value = [...selectedIds.value, id]
    }
  } else {
    selectedIds.value = selectedIds.value.filter((x) => x !== id)
  }
}

const selectedBytes = computed(() =>
  props.scan.targets
    .filter((t) => selectedIds.value.includes(t.id))
    .reduce((sum, t) => sum + t.sizeBytes, 0),
)

const msgClass = computed(() =>
  props.messageKind === 'err'
    ? 'text-bad'
    : props.messageKind === 'ok'
      ? 'text-good'
      : 'text-ink-secondary',
)
</script>

<template>
  <div class="flex flex-col gap-4 flex-1 min-h-0">
    <div class="flex items-center justify-between gap-3">
      <div>
        <h2 class="text-[16px] font-semibold text-ink">Smart Cache Cleaner</h2>
        <p class="text-[12.5px] text-ink-muted mt-0.5">
          Your <code class="font-mono text-ink-secondary">game-storage</code> folder is never modified so core FiveM files stay intact.
        </p>
      </div>

      <button
        type="button"
        class="btn-secondary h-8 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
        :disabled="props.loading"
        @click="emit('rescan')"
      >
        {{ props.loading ? 'Scanning…' : 'Rescan' }}
      </button>
    </div>

    <div
      v-if="props.scan.running"
      class="px-4 py-2.5 rounded-xl bg-warn/10 border border-warn/25 flex items-center justify-between gap-3 text-[12.5px] text-warn"
    >
      <span>FiveM is currently running. Quit FiveM before cleaning cache files.</span>
      <button
        type="button"
        class="btn-destructive h-7 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
        :disabled="props.killing"
        @click="emit('killFivem')"
      >
        {{ props.killing ? 'Quitting…' : 'Force Quit FiveM' }}
      </button>
    </div>

    <div v-if="props.scan.error" class="py-10 text-center text-[13px] text-warn">
      {{ props.scan.error }}
    </div>

    <div v-else class="apple-inset flex-1 min-h-0 overflow-auto rounded-xl divide-y divide-border">
      <div
        v-for="t in props.scan.targets"
        :key="t.id"
        class="px-4 py-3 flex items-center justify-between gap-4 hover:bg-white/[0.025] transition-colors"
      >
        <div class="flex items-center gap-3.5 min-w-0">
          <AppleSwitch
            :model-value="selectedIds.includes(t.id)"
            tone="accent"
            :label="`Select ${t.label}`"
            @update:model-value="(v) => setTarget(t.id, v)"
          />
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-[13.5px] font-medium text-ink truncate">{{ t.label }}</span>
              <span
                v-if="t.recommended"
                class="px-2 py-0.5 rounded-full bg-good/15 text-good text-[11px] font-semibold shrink-0"
              >
                Safe
              </span>
              <span
                v-else-if="t.caution"
                class="px-2 py-0.5 rounded-full bg-warn/15 text-warn text-[11px] font-semibold shrink-0"
              >
                Caution
              </span>
            </div>
            <p class="text-[12px] text-ink-muted mt-0.5 leading-snug">{{ t.description }}</p>
          </div>
        </div>

        <div class="text-right shrink-0">
          <span class="block text-[13px] font-mono tabular-nums font-semibold text-ink">
            {{ fmtBytes(t.sizeBytes) }}
          </span>
          <span class="block text-[11.5px] font-mono text-ink-muted">
            {{ t.fileCount }} {{ t.fileCount === 1 ? 'file' : 'files' }}
          </span>
        </div>
      </div>
    </div>

    <div class="flex items-center justify-between gap-3 pt-3 border-t border-border">
      <button
        type="button"
        class="btn-prominent h-9 px-5 rounded-xl text-[13px] font-semibold disabled:opacity-45 cursor-pointer"
        :disabled="props.cleaning || props.scan.running || !props.scan.ok || selectedIds.length === 0"
        @click="emit('clean', [...selectedIds])"
      >
        {{
          props.cleaning
            ? 'Cleaning…'
            : `Clean Selected (${fmtBytes(selectedBytes)})`
        }}
      </button>

      <p
        v-if="props.message"
        role="status"
        aria-live="polite"
        class="text-[12.5px] font-medium text-right"
        :class="msgClass"
      >
        {{ props.message }}
      </p>
    </div>
  </div>
</template>
