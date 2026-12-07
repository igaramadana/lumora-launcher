<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import type { EditableKeybind } from '@/composables/useFiveMSettings'
import type { KeybindPreset } from '@/types/launcher'
import { fivemKeyName, MAPPERS } from '@/utils/fivemKeys'
import AppleSwitch from '@/components/ui/AppleSwitch.vue'

interface Props {
  items: readonly EditableKeybind[]
  presets: readonly KeybindPreset[]
  message: string
  messageKind: '' | 'ok' | 'err'
  busy: boolean
}

interface Emits {
  add: []
  update: [
    id: number,
    patch: Partial<Pick<EditableKeybind, 'mapper' | 'key' | 'command' | 'disabled'>>,
  ]
  remove: [id: number]
  save: []
  reload: []
  savePreset: [name: string]
  applyPreset: [name: string]
  deletePreset: [name: string]
  errorMsg: [msg: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const search = shallowRef('')
const presetName = shallowRef('')

const visibleItems = computed(() => {
  const q = search.value.trim().toLowerCase()
  if (!q) return props.items
  return props.items.filter((b) =>
    [b.mapper, b.key, b.command, b.disabled ? 'disabled off' : 'active on']
      .join(' ')
      .toLowerCase()
      .includes(q),
  )
})

const countBadge = computed(() => {
  const total = props.items.length
  const offCount = props.items.filter((b) => b.disabled).length
  return offCount > 0
    ? `${total - offCount} active · ${offCount} disabled`
    : `${total} ${total === 1 ? 'bind' : 'binds'}`
})

const emptyLabel = computed(() =>
  props.items.length > 0 && visibleItems.value.length === 0
    ? 'No keybinds match your search.'
    : 'No global keybinds found in fivem.cfg. Click "Add Keybind" to create one.',
)

const msgClass = computed(() =>
  props.messageKind === 'err'
    ? 'text-bad'
    : props.messageKind === 'ok'
      ? 'text-good'
      : 'text-ink-secondary',
)

function mapperChoices(current: string): string[] {
  return (MAPPERS as readonly string[]).includes(current)
    ? [...MAPPERS]
    : [...MAPPERS, current]
}

function handleKeyDown(item: EditableKeybind, e: KeyboardEvent) {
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

function handleAdd() {
  search.value = ''
  emit('add')
}

function handleSavePreset() {
  const clean = presetName.value.trim()
  if (!clean) return
  emit('savePreset', clean)
  presetName.value = ''
}
</script>

<template>
  <div class="flex flex-col gap-3 flex-1 min-h-0">
    <!-- Top Row -->
    <div class="flex items-center justify-between gap-3">
      <div class="flex items-center gap-2.5">
        <h2 class="text-[16px] font-semibold text-ink">Global Keybinds</h2>
        <span class="px-2.5 py-0.5 rounded-full bg-white/[0.07] text-[11.5px] font-mono text-ink-muted">
          {{ countBadge }}
        </span>
      </div>

      <input
        v-model="search"
        type="search"
        aria-label="Search global keybinds"
        placeholder="Search key or command…"
        spellcheck="false"
        autocomplete="off"
        class="w-[236px] h-8 bg-surface-inset border border-border-strong focus:border-accent-text rounded-lg px-3 text-[12px] text-ink placeholder:text-ink-muted/70 transition-colors"
      />
    </div>

    <!-- Multi-Profile Preset Bar -->
    <div
      class="apple-inset px-3 py-2 rounded-xl flex flex-wrap items-center justify-between gap-2 text-[12px]"
    >
      <div class="flex flex-wrap items-center gap-1.5">
        <span class="font-medium text-ink-muted mr-1">Profiles:</span>
        <span v-if="props.presets.length === 0" class="text-ink-muted">
          None saved yet (e.g. Police, EMS, Civilian)
        </span>
        <div
          v-for="p in props.presets"
          :key="p.name"
          class="inline-flex items-center rounded-full bg-white/[0.07] border border-border overflow-hidden"
        >
          <button
            type="button"
            class="px-2.5 py-0.5 text-[11.5px] font-medium text-ink hover:bg-white/[0.1] transition-colors cursor-pointer"
            :title="`Load profile ${p.name} (${p.binds.length} binds)`"
            @click="emit('applyPreset', p.name)"
          >
            {{ p.name }}
          </button>
          <button
            type="button"
            :aria-label="`Delete profile ${p.name}`"
            class="px-1.5 py-0.5 text-ink-muted hover:text-bad hover:bg-bad/15 transition-colors cursor-pointer"
            @click="emit('deletePreset', p.name)"
          >
            &#10005;
          </button>
        </div>
      </div>

      <div class="flex items-center gap-1.5">
        <input
          v-model="presetName"
          type="text"
          maxlength="28"
          placeholder="Profile name (e.g. Police)"
          class="w-[164px] h-7 bg-canvas border border-border focus:border-accent-text rounded-lg px-2.5 text-[11.5px] text-ink"
          @keydown.enter="handleSavePreset"
        />
        <button
          type="button"
          class="btn-secondary h-7 px-2.5 rounded-lg text-[11.5px] font-medium cursor-pointer disabled:opacity-45"
          :disabled="props.busy || !presetName.trim()"
          @click="handleSavePreset"
        >
          Save Profile
        </button>
      </div>
    </div>

    <!-- Table -->
    <div class="apple-inset flex-1 min-h-0 overflow-auto rounded-xl">
      <table class="w-full border-collapse text-[13px]">
        <thead>
          <tr class="text-ink-muted text-[11.5px] text-left">
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium w-[24%]">
              Input
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium w-[19%]">
              Key
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-3 py-2 font-medium">
              Command
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-2 py-2 font-medium w-[70px] text-center">
              Active
            </th>
            <th class="sticky top-0 z-10 bg-surface-raised px-2 py-2 font-medium w-[42px]" />
          </tr>
        </thead>
        <tbody class="divide-y divide-border">
          <tr
            v-for="item in visibleItems"
            :key="item._id"
            :class="{
              'bg-warn/5': item.dirty,
              'opacity-55': item.disabled,
            }"
          >
            <td class="px-2.5 py-1.5">
              <select
                :value="item.mapper"
                aria-label="Input mapper"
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
                aria-label="Bound key"
                maxlength="32"
                spellcheck="false"
                :placeholder="item.mapper === 'KEYBOARD' ? 'Press a key…' : 'KEY_NAME'"
                class="w-full h-8 bg-canvas border border-border focus:border-accent-text rounded-lg px-2.5 text-[12px] font-mono text-ink"
                @keydown="handleKeyDown(item, $event)"
                @beforeinput="(e) => { if (item.mapper === 'KEYBOARD') e.preventDefault() }"
                @input="emit('update', item._id, { key: ($event.target as HTMLInputElement).value })"
              />
            </td>
            <td class="px-2.5 py-1.5">
              <input
                :value="item.command"
                aria-label="Keybind command"
                maxlength="200"
                spellcheck="false"
                placeholder="e tablet"
                class="w-full h-8 bg-canvas border border-border focus:border-accent-text rounded-lg px-2.5 text-[12px] font-mono text-ink"
                @input="emit('update', item._id, { command: ($event.target as HTMLInputElement).value })"
                @keydown.enter="emit('save')"
              />
            </td>
            <td class="px-2 py-1.5 text-center">
              <div class="inline-flex items-center justify-center">
                <AppleSwitch
                  :model-value="!item.disabled"
                  label="Toggle keybind active"
                  @update:model-value="(on) => emit('update', item._id, { disabled: !on })"
                />
              </div>
            </td>
            <td class="px-2 py-1.5 text-center">
              <button
                type="button"
                aria-label="Remove keybind"
                title="Remove"
                class="w-7 h-7 rounded-lg text-ink-muted hover:text-bad hover:bg-bad/15 transition-colors cursor-pointer"
                @click="emit('remove', item._id)"
              >
                &#10005;
              </button>
            </td>
          </tr>
        </tbody>
      </table>

      <div v-if="visibleItems.length === 0" class="py-10 px-4 text-center text-[13px] text-ink-muted">
        {{ emptyLabel }}
      </div>
    </div>

    <!-- Bottom Action Bar -->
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
          @click="handleAdd"
        >
          Add Keybind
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
