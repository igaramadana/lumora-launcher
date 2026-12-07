<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import type { EditableServerBind } from '@/composables/useFiveMSettings'
import { fivemKeyName, MAPPERS } from '@/utils/fivemKeys'

interface Props {
  items: readonly EditableServerBind[]
  loading: boolean
  hasError: boolean
  message: string
  messageKind: '' | 'ok' | 'err'
  busy: boolean
}

interface Emits {
  update: [id: number, patch: { mapper?: string; key?: string }]
  save: []
  reload: []
  errorMsg: [msg: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const search = shallowRef('')

const visibleItems = computed(() => {
  const q = search.value.trim().toLowerCase()
  if (!q) return props.items
  return props.items.filter((b) =>
    [b.resource, b.command, b.mapper, b.key].join(' ').toLowerCase().includes(q),
  )
})

const dirtyCount = computed(
  () =>
    props.items.filter(
      (b) =>
        b.mapper !== b.initialMapper || b.key.trim().toUpperCase() !== b.initialKey,
    ).length,
)

const countBadge = computed(() => {
  if (props.loading) return 'Loading…'
  if (props.hasError) return '—'
  const noun = props.items.length === 1 ? 'bind' : 'binds'
  return dirtyCount.value > 0
    ? `${props.items.length} ${noun} · ${dirtyCount.value} modified`
    : `${props.items.length} ${noun}`
})

const emptyLabel = computed(() =>
  props.items.length > 0 && visibleItems.value.length === 0
    ? 'No resources or commands match your search.'
    : 'No Lumora Roleplay resource keybinds found in fivem.cfg yet.',
)

const msgClass = computed(() =>
  props.messageKind === 'err'
    ? 'text-bad'
    : props.messageKind === 'ok'
      ? 'text-good'
      : 'text-ink-secondary',
)

function isDirty(b: EditableServerBind): boolean {
  return b.mapper !== b.initialMapper || b.key.trim().toUpperCase() !== b.initialKey
}

function mapperChoices(current: string): string[] {
  return (MAPPERS as readonly string[]).includes(current)
    ? [...MAPPERS]
    : [...MAPPERS, current]
}

function handleKeyDown(item: EditableServerBind, e: KeyboardEvent) {
  if (item.mapper !== 'KEYBOARD') return
  if ((e.ctrlKey && e.key.toLowerCase() === 'v') || e.key === 'Unidentified') return
  e.preventDefault()
  e.stopPropagation()
  const mapped = fivemKeyName(e.code)
  if (!mapped) {
    emit('errorMsg', `Key "${e.code || e.key}" does not map to a FiveM control name.`)
    return
  }
  emit('errorMsg', '')
  emit('update', item._id, { key: mapped })
}
</script>

<template>
  <div class="flex flex-col gap-3 flex-1 min-h-0">
    <div class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-2.5">
        <h2 class="text-[16px] font-semibold text-ink">Lumora Server Keybinds</h2>
        <span class="px-2.5 py-0.5 rounded-full bg-white/[0.07] text-[11.5px] font-mono text-ink-muted">
          {{ countBadge }}
        </span>
      </div>

      <input
        v-model="search"
        type="search"
        aria-label="Search Lumora keybinds"
        placeholder="Search resource, command, or key…"
        spellcheck="false"
        autocomplete="off"
        class="w-[250px] h-8 bg-surface-inset border border-border-strong focus:border-accent-text rounded-lg px-3 text-[12px] text-ink placeholder:text-ink-muted/70 transition-colors"
      />
    </div>

    <div class="apple-inset flex-1 min-h-0 overflow-auto rounded-xl">
      <table class="w-full table-fixed border-collapse text-[13px]">
        <thead>
          <tr class="text-ink-muted text-[11.5px] text-left">
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium w-[25%]">
              Resource
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium">
              Command
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium w-[23%]">
              Input
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium w-[20%]">
              Key
            </th>
          </tr>
        </thead>
        <tbody class="divide-y divide-border">
          <tr
            v-for="item in visibleItems"
            :key="item._id"
            :class="{ 'bg-warn/5': isDirty(item) }"
          >
            <td class="px-3 py-2">
              <div class="truncate text-[12px] font-mono text-ink-secondary" :title="item.resource">
                {{ item.resource }}
              </div>
            </td>
            <td class="px-3 py-2">
              <div class="truncate text-[12px] font-mono text-ink" :title="item.command">
                {{ item.command }}
              </div>
            </td>
            <td class="px-2.5 py-1.5">
              <select
                :value="item.mapper"
                aria-label="Resource input mapper"
                class="w-full h-8 bg-canvas border border-border focus:border-accent-text rounded-lg px-2 text-[12px] font-mono text-ink"
                @change="emit('update', item._id, { mapper: ($event.target as HTMLSelectElement).value })"
              >
                <option v-for="m in mapperChoices(item.mapper)" :key="m" :value="m">
                  {{ m }}
                </option>
              </select>
            </td>
            <td class="px-2.5 py-1.5">
              <input
                :value="item.key"
                aria-label="Resource bound key"
                maxlength="32"
                spellcheck="false"
                :placeholder="item.mapper === 'KEYBOARD' ? 'Press a key…' : 'KEY_NAME'"
                class="w-full h-8 bg-canvas border border-border focus:border-accent-text rounded-lg px-2.5 text-[12px] font-mono text-ink"
                @keydown="handleKeyDown(item, $event)"
                @beforeinput="(e) => { if (item.mapper === 'KEYBOARD') e.preventDefault() }"
                @input="emit('update', item._id, { key: ($event.target as HTMLInputElement).value })"
              />
            </td>
          </tr>
        </tbody>
      </table>

      <div
        v-if="!props.hasError && visibleItems.length === 0"
        class="py-10 px-4 text-center text-[13px] text-ink-muted"
      >
        {{ emptyLabel }}
      </div>
    </div>

    <div class="flex items-center justify-between gap-3 pt-1">
      <div class="flex items-center gap-2">
        <button
          type="button"
          class="btn-prominent h-9 px-4 rounded-xl text-[13px] font-semibold disabled:opacity-45 cursor-pointer"
          :disabled="props.busy"
          @click="emit('save')"
        >
          Save Keybinds
        </button>
        <button
          type="button"
          class="btn-secondary h-9 px-3.5 rounded-xl text-[13px] font-medium cursor-pointer"
          @click="emit('reload')"
        >
          Reload
        </button>
      </div>

      <p
        v-if="props.message"
        role="status"
        aria-live="polite"
        class="text-[12px] font-medium text-right"
        :class="msgClass"
      >
        {{ props.message }}
      </p>
    </div>
  </div>
</template>
