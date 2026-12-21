<script setup lang="ts">
import { computed, ref } from 'vue'
import { ArrowDown, ArrowUp, Trash2, X } from '@lucide/vue'
import { decode, nameOf } from '../crosshair'
import { cycleEnabled, keyError, slots, type Binding, type Config } from '../types/config'
import DialogBox from './DialogBox.vue'
import Reticle from './Reticle.vue'

const props = defineProps<{
  draft: Config
  codes: string[]
  index: number
  cycle: boolean
}>()
const emit = defineEmits<{
  close: []
  remove: []
  submit: [binding: Binding]
  submitCycle: [key: string, pool: string[]]
}>()
const old = props.draft.bindings[props.index]
const taken = props.draft.bindings.filter((_, i) => i !== props.index).map(b => b.key)
if (!props.cycle && cycleEnabled(props.draft)) taken.push(props.draft.cycle_key)
const free = slots.findIndex((_, i) => !props.draft.bindings.some(b => b.slot === i + 1))
const key = ref(props.cycle ? props.draft.cycle_key : old?.key ?? '')
const slot = ref(old?.slot ?? (free + 1 || 1))
const previous = old?.code ?? ''
const code = ref(props.codes.includes(previous) ? previous : '')
// 先编辑副本，点击取消不会影响草稿。
const pool = ref([...props.draft.cycle_pool])
const available = computed(() => props.codes.filter(c => !pool.value.includes(c)))

function addToPool(event: Event) {
  const select = event.target as HTMLSelectElement
  if (available.value.includes(select.value)) pool.value.push(select.value)
  select.value = ''
}

function move(index: number, offset: number) {
  const target = index + offset
  if (target < 0 || target >= pool.value.length) return
  const [item] = pool.value.splice(index, 1)
  pool.value.splice(target, 0, item)
}

const error = computed(() => {
  if (props.cycle) {
    if (new Set(pool.value).size !== pool.value.length) return '请移除重复的准星'
    if (pool.value.some(c => !props.codes.includes(c) || !decode(c))) return '请移除失效的准星'
    return key.value && pool.value.length ? keyError(key.value, taken) : ''
  }
  if (!key.value) return '请录入按键'
  const problem = keyError(key.value, taken)
  if (problem) return problem
  if (!slots[slot.value - 1]) return '请选择武器槽位'
  if (!props.codes.includes(code.value)) return '请从准星库中选择准星'
  return decode(code.value) ? '' : '这条准星代码无效，请重新选择'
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
  if (error.value) return
  if (props.cycle) emit('submitCycle', key.value, [...pool.value])
  else emit('submit', { key: key.value, slot: slot.value, code: code.value })
}
</script>

<template>
  <DialogBox :title="cycle ? '轮换池' : old ? '编辑绑定' : '添加绑定'" @close="emit('close')">
    <form @submit.prevent="submit">
      <p v-if="cycle" class="muted">按列表顺序循环切换准星，当前武器保持不变。</p>
      <div class="field-row">
        <label class="field">{{ cycle ? '轮换键' : '按键' }}
          <input autofocus placeholder="按下一个键" :value="key" @keydown="capture"
            @input="key = ($event.target as HTMLInputElement).value.trim().toUpperCase()" @focus="($event.target as HTMLInputElement).select()" />
        </label>
        <label v-if="!cycle" class="field">武器槽位
          <select v-model="slot">
            <option v-for="(name, i) in slots" :value="i + 1" :key="name">{{ name }} · slot{{ i + 1 }}</option>
          </select>
        </label>
      </div>
      <small v-if="cycle">清空按键可暂停轮换，已选准星和顺序会保留。</small>
      <small v-else>按退格键清空，也可以粘贴按键名，例如 MOUSE4。</small>
      <template v-if="cycle">
        <label class="field">轮换顺序 · {{ pool.length }}
          <select aria-label="添加到轮换池" :disabled="!available.length" @change="addToPool">
            <option value="" disabled selected>{{ !codes.length ? '请先在准星库添加准星' : available.length ? '从准星库添加…' : '已添加全部准星' }}</option>
            <option v-for="item in available" :key="item" :value="item" :disabled="!decode(item)">{{ nameOf(item) }}</option>
          </select>
        </label>
        <ol v-if="pool.length" class="pool-list">
          <li v-for="(item, i) in pool" :key="item + i">
            <small>{{ i + 1 }}</small>
            <span class="sample"><Reticle :code="item" /></span>
            <span class="truncate" :title="nameOf(item)">{{ nameOf(item) }}</span>
            <button type="button" class="icon-btn" :disabled="i === 0" :aria-label="'上移 ' + nameOf(item)" title="上移" @click="move(i, -1)"><ArrowUp :size="16" /></button>
            <button type="button" class="icon-btn" :disabled="i === pool.length - 1" :aria-label="'下移 ' + nameOf(item)" title="下移" @click="move(i, 1)"><ArrowDown :size="16" /></button>
            <button type="button" class="icon-btn" :aria-label="'移出轮换池 ' + nameOf(item)" title="移出轮换池" @click="pool.splice(i, 1)"><X :size="16" /></button>
          </li>
        </ol>
        <p v-else class="muted">轮换池为空时不启用轮换键。</p>
      </template>
      <template v-else>
        <label class="field">准星
          <select v-model="code" :disabled="!codes.length">
            <option disabled value="">{{ codes.length ? '请选择准星' : '请先在准星库添加准星' }}</option>
            <option v-for="item in codes" :value="item" :key="item">{{ nameOf(item) }}</option>
          </select>
        </label>
      </template>
      <p v-if="error && (cycle || key || code && !decode(code))" class="error" role="alert">{{ error }}</p>
      <div class="actions">
        <button v-if="old" type="button" class="text-btn danger" @click="emit('remove')"><Trash2 :size="16" />移除绑定</button>
        <button v-if="cycle && key" type="button" class="text-btn danger" @click="key = ''">清空按键</button>
        <button type="button" class="button" @click="emit('close')">取消</button>
        <button class="button primary" :disabled="!!error" type="submit">确定</button>
      </div>
    </form>
  </DialogBox>
</template>

<style scoped>
.pool-list { padding: 0; margin: 0; max-height: 28vh; overflow-y: auto; }
.pool-list li { display: flex; align-items: center; gap: 6px; padding: 6px 0; }
.pool-list li + li { border-top: 1px solid var(--line); }
.pool-list small { min-width: 22px; text-align: center; }
.pool-list .sample { width: 32px; height: 32px; display: grid; place-items: center; background: #343842; border-radius: 8px; }
.pool-list .truncate { flex: 1; margin-left: 4px; }
</style>
