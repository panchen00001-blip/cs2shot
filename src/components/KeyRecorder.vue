<script setup lang="ts">
import { ref, watch } from 'vue'
import { X } from '@lucide/vue'
import { keyboardBinding, keyLabel, mouseBinding, wheelBinding } from '../keyNames'

defineProps<{ label: string }>()
const key = defineModel<string>({ required: true })
const trigger = ref<HTMLButtonElement>()
const recording = ref(false)

function cancel() {
  recording.value = false
}

function accept(value: string | undefined) {
  if (value === undefined) return
  key.value = value
  cancel()
}

function onKeydown(e: KeyboardEvent) {
  if (e.code === 'Tab') return
  if (!recording.value) {
    // 长按空格录入后，忽略重复事件，避免再次激活按钮。
    if (e.repeat) e.preventDefault()
    return
  }
  e.preventDefault()
  if (e.code === 'Escape') return cancel()
  if (e.repeat || e.isComposing || e.metaKey || e.ctrlKey || e.altKey) return
  if (e.code === 'Backspace' || e.code === 'Delete') return accept('')
  accept(keyboardBinding(e.code))
}

function onMouse(e: MouseEvent) {
  // 点击清空、取消、下拉框时，保留控件原有行为。
  const control = e.target instanceof Element && e.target.closest('button, select, label, input, textarea, a')
  if (e.button === 0 && control && control !== trigger.value) return cancel()

  // 左键在 click 时确认，右键在 contextmenu 时确认，避免点击穿透和系统菜单。
  e.preventDefault()
  e.stopPropagation()
  if (e.type === 'mousedown') return
  if (e.type === 'mouseup' && (e.button === 0 || e.button === 2)) return
  accept(mouseBinding(e.button))
}

function onWheel(e: WheelEvent) {
  e.preventDefault()
  e.stopPropagation()
  if (!e.ctrlKey) accept(wheelBinding(e.deltaY))
}

// 开始录入的那次点击已通过捕获阶段。只监听接下来的操作，退出或卸载时统一移除。
watch(recording, (active, _, onCleanup) => {
  if (!active) return
  const controller = new AbortController()
  const options = { capture: true, signal: controller.signal }
  window.addEventListener('mousedown', onMouse, options)
  window.addEventListener('click', onMouse, options)
  window.addEventListener('mouseup', onMouse, options)
  window.addEventListener('contextmenu', onMouse, options)
  window.addEventListener('wheel', onWheel, { ...options, passive: false })
  window.addEventListener('blur', cancel, { signal: controller.signal })
  onCleanup(() => controller.abort())
})
</script>

<template>
  <div class="field">
    <div class="key-heading">
      <label for="binding-key">{{ label }}</label>
      <small v-if="recording">Esc 取消录入</small>
    </div>
    <div class="key-box">
      <button
        id="binding-key" ref="trigger" type="button" autofocus
        class="key-trigger" :class="{ recording, 'is-empty': !key }"
        :aria-pressed="recording"
        @click="recording = true" @keydown="onKeydown" @blur="cancel"
      >
        <span aria-live="polite">{{ recording ? '等待按键…' : keyLabel(key) || '点击录入' }}</span>
      </button>
      <button v-if="key" type="button" class="clear-key" aria-label="清空按键" title="清空按键"
        @click="accept('')"><X :size="14" /></button>
    </div>
  </div>
</template>

<style scoped>
.key-heading { display: flex; align-items: center; justify-content: space-between; }
.key-heading small { color: var(--primary); }
.key-box { position: relative; }
.key-trigger {
  width: 100%;
  height: 42px;
  justify-content: flex-start;
  padding: 0 30px 0 11px;
  font-size: 14px;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 8px;
}
.key-trigger.is-empty { color: var(--muted); }
.key-trigger:hover { border-color: var(--primary); }
.key-trigger.recording {
  background: var(--tint);
  border-color: var(--primary);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--primary) 14%, transparent);
  color: var(--primary);
  outline: none;
}
.clear-key {
  position: absolute;
  top: 2px;
  right: 2px;
  width: 22px;
  height: 22px;
  border-radius: 6px;
  color: var(--muted);
}
.clear-key:hover { color: var(--text); background: var(--nav); }
</style>
