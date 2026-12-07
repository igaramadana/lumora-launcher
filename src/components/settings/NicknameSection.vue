<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'

interface Props {
  nickname: string
  keptNick: string
  message: string
  messageKind: '' | 'ok' | 'err'
  busy: boolean
}

interface Emits {
  save: [value: string]
  reset: []
  keep: [value: string]
  unkeep: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const draft = shallowRef(props.nickname)

watch(
  () => props.nickname,
  (val) => {
    draft.value = val
  },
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
  <div class="flex flex-col gap-5 max-w-[600px]">
    <div class="flex items-start justify-between gap-4">
      <div>
        <h2 class="text-[16px] font-semibold text-ink">FiveM Nickname</h2>
        <p class="text-[12.5px] text-ink-muted mt-0.5">
          Synchronized with <code class="font-mono text-accent-text">cl_nickname</code> in
          <code class="font-mono text-ink-secondary">fivem.cfg</code> and FiveM Local Settings.
        </p>
      </div>
      <span
        v-if="props.keptNick"
        class="px-2.5 py-1 rounded-full bg-accent-soft text-accent-text text-[11.5px] font-semibold shrink-0"
      >
        Keep Active: {{ props.keptNick }}
      </span>
    </div>

    <div class="apple-inset rounded-xl p-4 flex flex-col gap-2.5">
      <label for="lumora-nick-input" class="text-[12px] font-medium text-ink-secondary">
        Player Name (maximum 30 characters)
      </label>
      <div class="flex items-center gap-2">
        <input
          id="lumora-nick-input"
          v-model="draft"
          type="text"
          maxlength="30"
          spellcheck="false"
          autocomplete="off"
          placeholder="Enter your FiveM nickname"
          class="flex-1 h-9 bg-canvas border border-border-strong focus:border-accent-text rounded-lg px-3 text-[13px] text-ink placeholder:text-ink-muted/70 transition-colors"
          @keydown.enter="emit('save', draft)"
        />
        <button
          type="button"
          class="btn-prominent h-9 px-4 rounded-lg text-[13px] font-semibold disabled:opacity-45 cursor-pointer"
          :disabled="props.busy"
          @click="emit('save', draft)"
        >
          Save
        </button>
        <button
          type="button"
          class="btn-secondary h-9 px-3.5 rounded-lg text-[13px] font-medium disabled:opacity-45 cursor-pointer"
          :disabled="props.busy"
          @click="emit('reset')"
        >
          Reset
        </button>
      </div>
    </div>

    <div class="apple-inset rounded-xl p-4 flex flex-col gap-3">
      <div>
        <h3 class="text-[14px] font-semibold text-ink">Keep for Lumora</h3>
        <p class="text-[12px] text-ink-muted mt-0.5">
          Lock this nickname so Lumora Launcher automatically reapplies it every time you connect.
        </p>
      </div>
      <div class="flex items-center gap-2">
        <button
          type="button"
          class="btn-secondary h-9 px-4 rounded-lg text-[12.5px] font-medium disabled:opacity-45 cursor-pointer"
          :disabled="props.busy"
          @click="emit('keep', draft)"
        >
          Save to Keep for Lumora
        </button>
        <button
          v-if="props.keptNick"
          type="button"
          class="btn-destructive h-9 px-4 rounded-lg text-[12.5px] font-medium disabled:opacity-45 cursor-pointer"
          :disabled="props.busy"
          @click="emit('unkeep')"
        >
          Clear Keep
        </button>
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
