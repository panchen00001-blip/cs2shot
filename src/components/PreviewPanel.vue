<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, ChevronDown, Copy, Image as Picture, Maximize, Minus, Plus } from '@lucide/vue'
import { decode, nameOf } from '../crosshair'
import Reticle from './Reticle.vue'
import DialogBox from './DialogBox.vue'

const props = defineProps<{ code: string }>()
const emit = defineEmits<{ notify: [text: string] }>()
const mark = computed(() => decode(props.code))
const zoom = ref(1)
const scene = ref('harbour')
const expanded = ref(false)
const copied = ref(false)

async function copyCode() {
  try {
    await navigator.clipboard.writeText(props.code)
    copied.value = true
    setTimeout(() => { copied.value = false }, 1500)
  } catch {
    emit('notify', '复制失败，请选中代码手动复制')
  }
}
</script>

<template>
  <section class="panel preview-panel" aria-label="准星预览">
    <header class="panel-head">
      <h2>准星预览</h2>
      <button class="icon-btn" title="放大预览" aria-label="放大预览" @click="expanded = true">
        <Maximize :size="17" />
      </button>
    </header>

    <component :is="expanded ? DialogBox : 'div'" class="preview-frame" :title="expanded ? nameOf(code) : undefined"
      @close="expanded = false">
      <div class="scene" :class="scene">
        <Reticle v-if="mark" :code="code" :zoom="zoom" />
        <div v-else class="no-mark">{{ code ? '无法解析这条准星代码' : '选择一条准星以预览' }}</div>
        <div class="scene-tools">
          <label class="scene-switch">
            <Picture :size="15" />
            <select v-model="scene" aria-label="预览背景">
              <option value="harbour">海港小镇</option>
              <option value="dark-grid">深色网格</option>
              <option value="light-grid">浅色网格</option>
            </select>
            <ChevronDown :size="13" />
          </label>
          <div class="zoom">
            <button aria-label="缩小准星" :disabled="zoom <= 1" @click="zoom--"><Minus :size="15" /></button>
            <button aria-label="还原为一倍" title="还原为一倍" @click="zoom = 1">{{ zoom }}×</button>
            <button aria-label="放大准星" :disabled="zoom >= 8" @click="zoom++"><Plus :size="15" /></button>
          </div>
        </div>
      </div>
    </component>

    <div class="details">
      <div class="preset-heading">
        <div class="preset-name">
          <h3>{{ nameOf(code) }}</h3>
          <code :title="code">{{ code || '添加绑定或从准星库中选择' }}</code>
        </div>
        <button type="button" class="icon-btn" title="复制准星代码" aria-label="复制准星代码" :disabled="!code" @click="copyCode">
          <Check v-if="copied" class="success" /><Copy v-else :size="17" />
        </button>
      </div>
      <dl class="metrics">
        <div><dt>长度</dt><dd>{{ mark?.length ?? '—' }}</dd></div>
        <div><dt>粗细</dt><dd>{{ mark?.width ?? '—' }}</dd></div>
        <div><dt>间隙</dt><dd>{{ mark?.gap ?? '—' }}</dd></div>
        <div>
          <dt>颜色</dt>
          <dd class="color-value"><i v-if="mark" :style="{ background: mark.color }"></i>{{ mark?.color ?? '—' }}</dd>
        </div>
      </dl>
    </div>
  </section>
</template>

<style scoped>
.preview-panel { display: flex; flex-direction: column; min-width: 0; }
.preview-panel .panel-head { padding-right: calc(var(--pad) - 6px); }
.preview-frame { flex: 1; display: flex; margin: 0 var(--pad); min-height: 160px; }
dialog.preview-frame { margin: auto; width: min(94vw, 1500px); display: block; }
dialog .scene { height: min(calc(94vw * 9 / 16 - 20px), 74vh); }
.scene {
  position: relative;
  display: grid;
  place-items: center;
  width: 100%;
  isolation: isolate;
  overflow: hidden;
  border-radius: 11px;
  box-shadow: inset 0 0 0 1px #0000000a;
}
.scene :deep(.reticle) { position: absolute; }
.harbour { background: #c4b5a4 url('../assets/harbour.png') center / cover no-repeat; }
.dark-grid, .light-grid {
  background-image: linear-gradient(90deg, var(--line) 1px, transparent 1px),
                    linear-gradient(0deg, var(--line) 1px, transparent 1px);
  background-size: 24px 24px;
  background-position: center;
}
.dark-grid { --line: #ffffff0d; background-color: #212328; }
.light-grid { --line: #1e242b12; background-color: #f6f7f9; }
.scene-tools {
  display: flex;
  justify-content: space-between;
  position: absolute;
  inset: auto 14px 14px;
}
.scene-switch, .zoom, .no-mark {
  display: flex;
  position: relative;
  align-items: center;
  background: rgb(22 25 32 / 58%);
  backdrop-filter: blur(14px);
  border-radius: 8px;
  color: white;
  height: 32px;
  font-size: 12px;
  box-shadow: inset 0 0 0 1px #ffffff20, 0 1px 4px #0001;
}
.no-mark { padding: 0 12px; }
.scene-switch svg { pointer-events: none; position: absolute; }
.scene-switch svg:first-child { left: 10px; }
.scene-switch svg:last-child { right: 8px; }
.scene-switch select {
  color: inherit;
  cursor: pointer;
  height: 100%;
  border: 0;
  padding: 0 26px 0 32px;
  appearance: none;
  background: transparent;
}
.scene-switch option { color: var(--text); background: var(--paper); }
.zoom button { height: 100%; min-width: 31px; border-radius: 8px; font-size: 13px; font-weight: 600; }
.zoom button:enabled:hover, .scene-switch:hover { background-color: #15171b99; }
.details { padding: var(--pad); }
.preset-heading { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.preset-name { min-width: 0; }
.preset-name code { display: block; font-size: 13px; color: var(--muted); margin-top: 5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: all; }
.metrics {
  display: grid;
  grid-template-columns: 1fr 1fr 1fr auto;
  margin: var(--pad) 0 0;
  padding-top: var(--pad);
  border-top: 1px solid var(--line);
}
.metrics > div:not(:first-child) { padding-left: clamp(12px, 2.2vw, 36px); border-left: 1px solid var(--line); }
dt { color: var(--muted); font-size: 12px; }
dd { margin: 5px 0 0; font-size: 17px; font-weight: 600; line-height: 21px; font-variant-numeric: tabular-nums; }
.color-value { display: flex; align-items: center; gap: 7px; font-size: 14px; }
.color-value i { width: 14px; height: 14px; border-radius: 4px; border: 1px solid #0001; }
@media (max-height: 650px) {
  .preview-frame { min-height: 142px; }
  .metrics { margin-top: 12px; padding-top: 12px; }
}
@media (max-width: 720px) {
  .preview-frame { min-height: auto; aspect-ratio: 16 / 9; }
  .scene-tools { inset: auto 8px 8px; }
}
</style>
