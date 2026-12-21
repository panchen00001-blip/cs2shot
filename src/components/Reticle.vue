<script setup lang="ts">
import { computed } from 'vue'
import { decode } from '../crosshair'

const props = defineProps<{ code: string; zoom?: number }>()
const mark = computed(() => decode(props.code))
const size = computed(() => {
  const m = mark.value
  return m ? Math.max(1, Math.abs(m.gap), m.gap + m.length, m.width / 2) + m.outline : 1
})
const pixels = computed(() => props.zoom ? 2 * size.value * props.zoom : Math.min(20, 4 * size.value))
</script>

<template>
  <svg v-if="mark" :width="pixels" :height="pixels" :viewBox="[-size, -size, 2 * size, 2 * size].join(' ')"
    aria-hidden="true" shape-rendering="crispEdges" class="reticle">
    <g v-for="o in mark.outline ? [mark.outline, 0] : [0]" :key="o"
       :fill="o ? mark.outlineColor : mark.color" :opacity="o ? mark.outlineAlpha : mark.alpha">
      <rect v-for="angle in (mark.t ? [0, 90, 180] : [0, 90, 180, 270])" :key="angle"
        :transform="'rotate(' + angle + ')'" :x="mark.gap - o" :y="-mark.width / 2 - o"
        :width="mark.length + 2 * o" :height="mark.width + 2 * o" />
      <rect v-if="mark.dot" :x="-mark.width / 2 - o" :y="-mark.width / 2 - o"
        :width="mark.width + 2 * o" :height="mark.width + 2 * o" />
    </g>
  </svg>
  <span v-else aria-hidden="true">—</span>
</template>
