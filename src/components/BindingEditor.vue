<script setup lang="ts">
import { computed, ref } from 'vue'
import { Trash2 } from '@lucide/vue'
import { decode, nameOf } from '../crosshair'
import { keyError, slots, type Binding, type Config } from '../types/config'
import DialogBox from './DialogBox.vue'

const props = defineProps<{
  draft: Config
  codes: string[]
  index: number
  initial: string
  cycle: boolean
}>()
const emit = defineEmits<{ close: []; remove: []; submit: [binding: Binding] }>()
const old = props.draft.bindings[props.index]
const taken = props.draft.bindings.filter((_, i) => i !== props.index).map(b => b.key)
if (!props.cycle) taken.push(props.draft.cycle_key)
const free = slots.findIndex((_, i) => !props.draft.bindings.some(b => b.slot === i + 1))
const key = ref(props.cycle ? props.draft.cycle_key : old?.key ?? '')
const slot = ref(old?.slot ?? (free + 1 || 1))
const code = ref(old?.code ?? (props.initial || props.codes[0] || ''))
const choice = ref(props.codes.includes(code.value) ? code.value : '')
const error = computed(() => {
  if (props.cycle && !key.value) return ''
  if (!key.value) return '请录入按键'
  const problem = keyError(key.value, taken)
  if (problem || props.cycle) return problem
  if (!slots[slot.value - 1]) return '请选择武器槽位'
  return decode(code.value) ? '' : '请填写有效的 46 位 CS 准星代码'
})

function capture(e: KeyboardEvent) {
  if (['Tab', 'Escape', 'Enter'].includes(e.key) || e.metaKey || e.ctrlKey || e.altKey) return
  e.preventDefault()
  const special: Record<string, string> = {
    Backspace: '', Delete: '', Space: 'SPACE', ArrowUp: 'UPARROW', ArrowDown: 'DOWNARROW',
    ArrowLeft: 'LEFTARROW', ArrowRight: 'RIGHTARROW', ShiftLeft: 'SHIFT', ShiftRight: 'RSHIFT',
  }
  const value = special[e.code] ?? e.code.replace(/^(Key|Digit)/, '')
  if (/^([A-Z0-9]|F([1-9]|1[0-2]))$/.test(value) || e.code in special) key.value = value
}

function submit() {
  if (!error.value) emit('submit', { key: key.value, slot: slot.value, code: code.value })
}
</script>

<template>
  <DialogBox :title="cycle ? '顺序切换准星' : old ? '编辑绑定' : '添加绑定'" @close="emit('close')">
    <form @submit.prevent="submit">
      <p v-if="cycle" class="muted">按绑定列表的顺序循环切换准星，不切换武器。清空按键即可关闭。</p>
      <div class="field-row">
        <label class="field">按键
          <input autofocus placeholder="按下一个键" :value="key" @keydown="capture"
            @input="key = ($event.target as HTMLInputElement).value.trim().toUpperCase()" @focus="($event.target as HTMLInputElement).select()" />
        </label>
        <label v-if="!cycle" class="field">武器槽位
          <select v-model="slot">
            <option v-for="(name, i) in slots" :value="i + 1" :key="name">{{ name }} · slot{{ i + 1 }}</option>
          </select>
        </label>
      </div>
      <small>按退格键清空，也可以粘贴按键名，例如 MOUSE4。</small>
      <template v-if="!cycle">
        <label class="field">准星
          <select v-model="choice" @change="code = choice">
            <option v-for="item in codes" :value="item" :key="item">{{ nameOf(item) }}</option>
            <option value="">粘贴准星代码…</option>
          </select>
        </label>
        <label v-if="!choice" class="field">准星代码
          <textarea v-model.trim="code" spellcheck="false" rows="2" placeholder="CS…" />
        </label>
      </template>
      <p v-if="error && (key || code && !decode(code))" class="error" role="alert">{{ error }}</p>
      <div class="actions">
        <button v-if="old" type="button" class="text-btn danger" @click="emit('remove')"><Trash2 :size="16" />移除绑定</button>
        <button v-if="cycle && key" type="button" class="text-btn danger" @click="key = ''">清空按键</button>
        <button type="button" class="button" @click="emit('close')">取消</button>
        <button class="button primary" :disabled="!!error" type="submit">确定</button>
      </div>
    </form>
  </DialogBox>
</template>
