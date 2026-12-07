<script setup lang="ts">
import { shallowRef, watch } from 'vue'
import type { RpcStatus } from '@/types/launcher'
import AppleSwitch from '@/components/ui/AppleSwitch.vue'

interface Props {
  rpc: RpcStatus
  busy: boolean
  message: string
}

interface Emits {
  save: [enabled: boolean, clientId: string]
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const enabledDraft = shallowRef(props.rpc.enabled)
const clientIdDraft = shallowRef(props.rpc.clientId)

watch(
  () => [props.rpc.enabled, props.rpc.clientId] as const,
  ([en, cid]) => {
    enabledDraft.value = en
    clientIdDraft.value = cid
  },
)
</script>

<template>
  <div class="flex flex-col gap-5 max-w-[600px]">
    <div class="flex items-start justify-between gap-4">
      <div>
        <h2 class="text-[16px] font-semibold text-ink">Discord Rich Presence</h2>
        <p class="text-[12.5px] text-ink-muted mt-0.5">
          Automatically display your Lumora Roleplay activity on your desktop Discord profile.
        </p>
      </div>
      <span
        class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11.5px] font-semibold shrink-0"
        :class="
          props.rpc.connected
            ? 'bg-good/15 text-good'
            : props.rpc.enabled
              ? 'bg-warn/15 text-warn'
              : 'bg-white/[0.07] text-ink-muted'
        "
      >
        <span
          class="w-1.5 h-1.5 rounded-full"
          :class="
            props.rpc.connected
              ? 'bg-good'
              : props.rpc.enabled
                ? 'bg-warn'
                : 'bg-ink-muted'
          "
          aria-hidden="true"
        />
        {{ props.rpc.connected ? 'Connected' : props.rpc.enabled ? 'Waiting' : 'Disabled' }}
      </span>
    </div>

    <div class="apple-inset rounded-xl divide-y divide-border">
      <div class="flex items-center justify-between gap-4 px-4 py-3.5">
        <div>
          <span class="block text-[13.5px] font-medium text-ink">Enable Discord Rich Presence</span>
          <span class="block text-[12px] text-ink-muted mt-0.5">
            Syncs every 20 seconds via Windows IPC while Discord desktop is open.
          </span>
        </div>
        <AppleSwitch
          v-model="enabledDraft"
          label="Enable Discord Rich Presence"
        />
      </div>

      <div class="px-4 py-3.5 flex flex-col gap-2">
        <label for="rpc-client-id" class="text-[12px] font-medium text-ink-secondary">
          Discord Application Client ID
        </label>
        <input
          id="rpc-client-id"
          v-model="clientIdDraft"
          type="text"
          spellcheck="false"
          placeholder="Enter Application ID from Discord Developer Portal"
          class="h-9 bg-canvas border border-border-strong focus:border-accent-text rounded-lg px-3 text-[13px] font-mono text-ink"
        />
        <p class="text-[11.5px] text-ink-muted leading-relaxed">
          Upload an image asset named <code class="font-mono text-accent-text">lumora_logo</code> under Rich Presence → Art Assets in the Discord Developer Portal.
        </p>
      </div>
    </div>

    <div class="flex items-center gap-3">
      <button
        type="button"
        class="btn-prominent h-9 px-5 rounded-xl text-[13px] font-semibold disabled:opacity-45 cursor-pointer"
        :disabled="props.busy"
        @click="emit('save', enabledDraft, clientIdDraft)"
      >
        {{ props.busy ? 'Connecting…' : 'Save & Connect' }}
      </button>
    </div>

    <p v-if="props.message || props.rpc.note" class="text-[12.5px] text-ink-secondary">
      {{ props.message || props.rpc.note }}
    </p>
  </div>
</template>
