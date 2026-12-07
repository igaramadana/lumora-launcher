<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import type { AccountProfile, ServerFeed } from '@/types/launcher'

interface Props {
  feed: ServerFeed
  feedLoading: boolean
  profile: AccountProfile
  discordClientId: string
  accountApiUrl: string
  authBusy: boolean
  accountMsg: string
  accountMsgKind: '' | 'ok' | 'err'
}

interface Emits {
  reloadFeed: []
  saveEndpoints: [clientId: string, apiUrl: string]
  loginDiscord: []
  logoutDiscord: []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const showConfig = shallowRef(false)
const clientIdDraft = shallowRef(props.discordClientId)
const apiUrlDraft = shallowRef(props.accountApiUrl)

watch(
  () => [props.discordClientId, props.accountApiUrl] as const,
  ([cid, url]) => {
    clientIdDraft.value = cid
    apiUrlDraft.value = url
  },
)

const whitelistBadgeClass = computed(() => {
  switch (props.profile.whitelistStatus) {
    case 'approved':
      return 'bg-good/15 text-good'
    case 'pending':
      return 'bg-warn/15 text-warn'
    case 'rejected':
      return 'bg-bad/15 text-bad'
    default:
      return 'bg-white/[0.07] text-ink-secondary'
  }
})

const accountMsgClass = computed(() =>
  props.accountMsgKind === 'err'
    ? 'text-bad'
    : props.accountMsgKind === 'ok'
      ? 'text-good'
      : 'text-ink-secondary',
)
</script>

<template>
  <section class="h-full flex flex-col gap-4">
    <div class="flex items-end justify-between gap-4">
      <div>
        <h1 class="text-[24px] font-semibold tracking-[-0.025em] text-ink leading-tight">
          Community & Account
        </h1>
        <p class="text-[13px] text-ink-muted mt-0.5">
          Server announcements, daily restart schedule, and Discord whitelist status.
        </p>
      </div>

      <button
        type="button"
        class="btn-secondary h-8 px-3.5 rounded-lg text-[12.5px] font-medium cursor-pointer disabled:opacity-45"
        :disabled="props.feedLoading"
        @click="emit('reloadFeed')"
      >
        {{ props.feedLoading ? 'Refreshing…' : 'Refresh' }}
      </button>
    </div>

    <div class="grid grid-cols-[1fr_316px] gap-4 flex-1 min-h-0">
      <!-- Left Column: Restart Schedule + Patch Notes -->
      <div class="flex flex-col gap-4 min-h-0">
        <div
          class="apple-card rounded-2xl px-5 py-3.5 flex flex-wrap items-center justify-between gap-3"
        >
          <span class="text-[13.5px] font-semibold text-ink">Daily City Restarts</span>
          <div class="flex flex-wrap items-center gap-2">
            <span
              v-for="slot in props.feed.restartSchedule"
              :key="slot"
              class="px-2.5 py-1 rounded-full bg-white/[0.07] text-ink text-[12px] font-mono tabular-nums font-medium"
            >
              {{ slot }}
            </span>
          </div>
        </div>

        <div class="apple-card rounded-2xl p-5 flex flex-col gap-3 flex-1 min-h-0 overflow-auto">
          <div class="flex items-center justify-between">
            <h2 class="text-[15px] font-semibold text-ink">Patch Notes & Announcements</h2>
            <span class="text-[12px] font-mono tabular-nums text-ink-muted">
              {{ props.feed.news.length }} {{ props.feed.news.length === 1 ? 'post' : 'posts' }}
            </span>
          </div>

          <div v-if="props.feed.news.length > 0" class="divide-y divide-border">
            <article
              v-for="item in props.feed.news"
              :key="item.id || item.title"
              class="py-3.5 first:pt-1 last:pb-0 flex flex-col gap-1.5"
            >
              <div class="flex items-center gap-2.5 text-[11.5px]">
                <span
                  v-if="item.tag"
                  class="px-2 py-0.5 rounded-full bg-accent-soft text-accent-text font-semibold"
                >
                  {{ item.tag }}
                </span>
                <span v-if="item.date" class="font-mono text-ink-muted">{{ item.date }}</span>
              </div>
              <h3 class="text-[14px] font-semibold text-ink leading-snug">{{ item.title }}</h3>
              <p class="text-[12.5px] text-ink-secondary leading-relaxed">{{ item.summary }}</p>
            </article>
          </div>

          <div v-else class="py-10 text-center text-[13px] text-ink-muted">
            No announcements published in <code class="font-mono text-ink-secondary">launcher.json</code> yet.
          </div>
        </div>
      </div>

      <!-- Right Inspector Column: Discord OAuth2 & Whitelist Card -->
      <aside class="apple-card rounded-2xl p-5 flex flex-col justify-between gap-4 overflow-auto">
        <div class="flex flex-col gap-4">
          <div class="flex items-center justify-between gap-2">
            <h2 class="text-[15px] font-semibold text-ink">Account & Whitelist</h2>
            <button
              type="button"
              class="text-[12px] font-medium text-accent-text hover:text-white transition-colors cursor-pointer"
              @click="showConfig = !showConfig"
            >
              {{ showConfig ? 'Done' : 'Configure API…' }}
            </button>
          </div>

          <div
            v-if="props.profile.loggedIn && props.profile.user"
            class="flex flex-col gap-3"
          >
            <div class="flex items-center gap-3">
              <img
                v-if="props.profile.user.avatar"
                :src="props.profile.user.avatar"
                :alt="props.profile.user.username"
                class="w-11 h-11 rounded-full object-cover bg-surface-inset shrink-0"
              />
              <div
                v-else
                class="w-11 h-11 rounded-full bg-accent-soft text-accent-text flex items-center justify-center text-[13px] font-bold shrink-0"
              >
                {{ props.profile.user.username.slice(0, 2).toUpperCase() }}
              </div>
              <div class="min-w-0">
                <p class="text-[14px] font-semibold text-ink truncate">
                  {{ props.profile.user.globalName || props.profile.user.username }}
                </p>
                <p class="text-[12px] font-mono text-ink-muted truncate">
                  @{{ props.profile.user.username }}
                </p>
              </div>
            </div>

            <div class="flex items-center justify-between gap-2 py-2.5 border-y border-border">
              <span class="text-[12px] text-ink-muted">Status</span>
              <span
                class="px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold"
                :class="whitelistBadgeClass"
              >
                {{ props.profile.whitelistLabel }}
              </span>
            </div>

            <div
              v-if="props.profile.queuePosition !== null"
              class="flex items-center justify-between text-[12px]"
            >
              <span class="text-ink-muted">Queue Position</span>
              <span class="font-mono font-semibold text-accent-text">
                #{{ props.profile.queuePosition }}
              </span>
            </div>

            <dl
              v-if="props.profile.character && props.profile.character.name"
              class="apple-inset rounded-xl p-3.5 flex flex-col gap-2 text-[12px]"
            >
              <div class="flex justify-between gap-2">
                <dt class="text-ink-muted">Character</dt>
                <dd class="font-semibold text-ink text-right">{{ props.profile.character.name }}</dd>
              </div>
              <div v-if="props.profile.character.job" class="flex justify-between gap-2">
                <dt class="text-ink-muted">Occupation</dt>
                <dd class="text-ink-secondary text-right">
                  {{ props.profile.character.job }}
                  <span v-if="props.profile.character.grade">
                    · {{ props.profile.character.grade }}
                  </span>
                </dd>
              </div>
              <div v-if="props.profile.character.citizenId" class="flex justify-between gap-2">
                <dt class="text-ink-muted">Citizen ID</dt>
                <dd class="font-mono text-ink-muted">{{ props.profile.character.citizenId }}</dd>
              </div>
            </dl>
          </div>

          <div v-else class="flex flex-col gap-2">
            <p class="text-[12.5px] text-ink-secondary leading-relaxed">
              Sign in with Discord to view your whitelist standing and Lumora Roleplay character summary.
            </p>
          </div>

          <p v-if="props.profile.note" class="text-[12px] text-ink-muted leading-relaxed">
            {{ props.profile.note }}
          </p>

          <!-- Collapsible OAuth / API Configuration -->
          <div v-if="showConfig" class="pt-3 border-t border-border flex flex-col gap-2.5">
            <div class="flex flex-col gap-1">
              <label for="oauth-cid" class="text-[11.5px] font-medium text-ink-secondary">
                Discord OAuth Client ID
              </label>
              <input
                id="oauth-cid"
                v-model="clientIdDraft"
                type="text"
                placeholder="e.g. 1234567890123456789"
                class="h-8 bg-surface-inset border border-border-strong focus:border-accent-text rounded-lg px-2.5 text-[12px] font-mono text-ink"
              />
            </div>
            <div class="flex flex-col gap-1">
              <label for="acc-api" class="text-[11.5px] font-medium text-ink-secondary">
                Account API URL (Optional)
              </label>
              <input
                id="acc-api"
                v-model="apiUrlDraft"
                type="url"
                placeholder="https://api.lumorarp.com/profile?discord_id={discord_id}"
                class="h-8 bg-surface-inset border border-border-strong focus:border-accent-text rounded-lg px-2.5 text-[12px] font-mono text-ink"
              />
            </div>
            <p class="text-[11.5px] text-ink-muted leading-relaxed">
              Discord Portal Redirect URI:
              <code class="font-mono text-accent-text">http://127.0.0.1:42919/callback</code>
            </p>
            <button
              type="button"
              class="btn-secondary h-8 px-3 rounded-lg text-[12px] font-medium cursor-pointer"
              :disabled="props.authBusy"
              @click="emit('saveEndpoints', clientIdDraft, apiUrlDraft)"
            >
              Save Configuration
            </button>
          </div>

          <p
            v-if="props.accountMsg"
            role="status"
            aria-live="polite"
            class="text-[12px] font-medium"
            :class="accountMsgClass"
          >
            {{ props.accountMsg }}
          </p>
        </div>

        <div class="pt-3 border-t border-border">
          <button
            v-if="!props.profile.loggedIn"
            type="button"
            class="btn-prominent w-full h-9 px-4 rounded-xl text-[13px] font-semibold disabled:opacity-45 cursor-pointer"
            :disabled="props.authBusy || !props.profile.oauthConfigured"
            @click="emit('loginDiscord')"
          >
            {{ props.authBusy ? 'Connecting…' : 'Sign In with Discord' }}
          </button>
          <button
            v-else
            type="button"
            class="btn-destructive w-full h-9 px-4 rounded-xl text-[13px] font-medium cursor-pointer"
            :disabled="props.authBusy"
            @click="emit('logoutDiscord')"
          >
            Sign Out
          </button>
        </div>
      </aside>
    </div>
  </section>
</template>
