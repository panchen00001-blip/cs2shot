<script setup lang="ts">
import { Bomb, Box, Flame } from '@lucide/vue'
defineProps<{ slot: number }>()
</script>

<template>
  <span class="weapon" aria-hidden="true">
    <svg v-if="slot <= 3" viewBox="0 0 96 36" fill="currentColor">
      <path v-if="slot === 1" d="M2 10h24l3-3h9V5h5v2h13V5h4v3h11v2h9V6h2l2 5h8v-1h3v5h-3v-1H72v2H59l-3 2h-5q1 8 8 12l-7 5q-8-7-10-17h-2v3q0 3-4 3h-4l-2 8-7-2 5-12h-5L2 25zm31 8-1 4h5l1-4h-2l-1 3-1-3z" fill-rule="evenodd" />
      <path v-else-if="slot === 2" d="M25 6h4V4h4v2h35V4h3v2h2v9h-9v3H50l-2 6H38l-2 9H22l5-17-4-2zm15 12-1 4h7l2-4h-5l1 3-3-1v-2z" fill-rule="evenodd" />
      <path v-else d="M8 16h28v-6h4v4h48q-8 11-27 11H40v2h-4v-4H8z"/>
    </svg>
    <Bomb v-else-if="slot === 5" :size="18" />
    <Flame v-else-if="slot === 10" :size="18" />
    <Box v-else :size="18" />
  </span>
</template>

<style scoped>
.weapon { display: inline-grid; place-items: center; width: 44px; color: var(--icon); }
.weapon svg:first-child:not(.lucide) { width: 100%; }
@media (max-width: 940px) and (min-width: 721px), (max-width: 440px) {
  .weapon { width: 30px; }
}
</style>
