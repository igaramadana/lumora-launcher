<script setup lang="ts">
interface Props {
  modelValue: boolean
  disabled?: boolean
  label?: string
  tone?: 'good' | 'accent'
}

interface Emits {
  'update:modelValue': [value: boolean]
}

const props = withDefaults(defineProps<Props>(), {
  disabled: false,
  label: '',
  tone: 'good',
})
const emit = defineEmits<Emits>()

function toggle() {
  if (props.disabled) return
  emit('update:modelValue', !props.modelValue)
}
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="props.modelValue"
    :aria-label="props.label || undefined"
    :disabled="props.disabled"
    class="relative inline-flex h-[22px] w-[38px] shrink-0 items-center rounded-full p-[2px] transition-colors duration-150 cursor-pointer disabled:opacity-45 disabled:cursor-default"
    :class="
      props.modelValue
        ? props.tone === 'accent'
          ? 'bg-accent'
          : 'bg-good'
        : 'bg-white/[0.14] hover:bg-white/[0.2]'
    "
    @click="toggle"
  >
    <span
      class="pointer-events-none block h-[18px] w-[18px] rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,0.4)] transition-transform duration-150"
      :class="props.modelValue ? 'translate-x-[16px]' : 'translate-x-0'"
      aria-hidden="true"
    />
  </button>
</template>
