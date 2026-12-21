<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { X } from '@lucide/vue'

defineProps<{ title: string }>()
const emit = defineEmits<{ close: [] }>()
const dialog = ref<HTMLDialogElement>()
onMounted(() => dialog.value?.showModal())
onBeforeUnmount(() => dialog.value?.close())
</script>

<template>
  <dialog ref="dialog" :aria-label="title" @cancel.prevent="emit('close')" @click.self="emit('close')">
    <div class="dialog-content">
      <div class="dialog-title">
        <h2>{{ title }}</h2>
        <button class="icon-btn" aria-label="关闭" type="button" @click="emit('close')"><X /></button>
      </div>
      <slot />
    </div>
  </dialog>
</template>
