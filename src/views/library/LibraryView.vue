<script setup lang="ts">
import { computed, ref } from 'vue'
import { Pencil, Plus, Search, Trash2 } from '@lucide/vue'
import { nameOf, decode, library } from '../../crosshair'
import { addCrosshair, deleteCrosshair, desktop, updateCrosshair } from '../../api/config'
import DialogBox from '../../components/DialogBox.vue'
import Reticle from '../../components/Reticle.vue'
import type { Binding } from '../../types/config'

const props = defineProps<{
  codes: string[]
  selected: string
  bindings: Binding[]
  savedBindings: Binding[]
}>()
const emit = defineEmits<{
  select: [code: string]
  replaceCode: [original: string, replacement: string]
  settings: []
}>()
const query = ref('')
const filtered = computed(() => props.codes.filter(code =>
  (nameOf(code) + ' ' + code).toLowerCase().includes(query.value.toLowerCase().trim())))

const mode = ref<'add' | 'edit' | 'delete' | null>(null)
const original = ref('')
const saving = ref(false)
const name = ref('')
const code = ref('')
const problem = ref('')

function keysFor(bindings: Binding[]) {
  return bindings.filter(b => b.code === original.value).map(b => b.key)
}

const draftKeys = computed(() => keysFor(props.bindings))
const usedKeys = computed(() => [...new Set([...keysFor(props.savedBindings), ...draftKeys.value])])

function openForm(action: 'add' | 'edit' | 'delete', target = '') {
  original.value = target
  name.value = action === 'add' ? '' : nameOf(target)
  code.value = target
  problem.value = ''
  mode.value = action
}

function close() {
  if (!saving.value) mode.value = null
}

async function remove() {
  if (saving.value || usedKeys.value.length) return
  const index = filtered.value.indexOf(original.value)
  const neighbor = filtered.value[index + 1] ?? filtered.value[index - 1] ?? ''
  const wasSelected = props.selected === original.value
  saving.value = true
  try {
    library.value = await deleteCrosshair(original.value)
    if (wasSelected) emit('select', neighbor)
    mode.value = null
  } catch (e) {
    problem.value = String(e)
  } finally {
    saving.value = false
  }
}

async function submit() {
  if (saving.value) return
  const title = name.value.trim()
  const value = code.value.trim()
  if (!title) {
    problem.value = '请填写准星名称'
    return
  }
  if (!decode(value)) {
    problem.value = '请输入一条有效的 46 位 CS 准星代码'
    return
  }
  if (value !== original.value && props.codes.includes(value)) {
    problem.value = '这条准星代码已经在库中'
    return
  }
  saving.value = true
  try {
    if (mode.value === 'edit') {
      library.value = await updateCrosshair(original.value, { name: title, code: value })
      if (value !== original.value) emit('replaceCode', original.value, value)
    } else {
      library.value = await addCrosshair(title, value)
    }
    query.value = ''
    emit('select', value)
    mode.value = null
  } catch (e) {
    problem.value = String(e)
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section class="panel library">
    <header class="panel-head">
      <h2>准星库</h2>
      <button class="text-btn" @click="openForm('add')"><Plus :size="16" />添加准星</button>
    </header>
    <label class="search">
      <Search :size="16" />
      <input type="search" placeholder="搜索名称或准星代码" aria-label="搜索准星" v-model="query" />
    </label>
    <div class="library-items">
      <div v-for="code in filtered" :key="code" class="library-row" :class="{ active: code === selected }">
        <button class="library-item" :aria-pressed="code === selected" @click="emit('select', code)">
          <span class="tile"><Reticle :code="code" /></span>
          <span class="item-title">
            <strong class="truncate" :title="nameOf(code)">{{ nameOf(code) }}</strong>
            <small class="truncate">{{ decode(code) ? code : '无法识别的准星代码' }}</small>
          </span>
        </button>
        <button class="icon-btn" title="编辑准星" :aria-label="'编辑准星 ' + nameOf(code)" @click="openForm('edit', code)">
          <Pencil :size="16" />
        </button>
        <button class="icon-btn remove" title="删除准星" :aria-label="'删除准星 ' + nameOf(code)" @click="openForm('delete', code)">
          <Trash2 :size="17" />
        </button>
      </div>
      <p v-if="!filtered.length" class="empty">{{ query ? '没有匹配的准星' : '点击右上角的「添加准星」录入第一条准星' }}</p>
    </div>
  </section>

  <DialogBox v-if="mode === 'delete' && usedKeys.length" title="请先解除绑定" @close="close">
    <p v-if="draftKeys.length">按键 {{ usedKeys.join('、') }} 正在使用「{{ name }}」。请在「按键配置」中移除相关绑定或改选其他准星，保存配置后再删除。</p>
    <p v-else>已保存的配置中，按键 {{ usedKeys.join('、') }} 仍绑定「{{ name }}」。请先保存当前配置，再删除准星。</p>
    <div class="actions">
      <button class="button" @click="close">取消</button>
      <button class="button primary" @click="emit('settings')">前往按键配置</button>
    </div>
  </DialogBox>

  <DialogBox v-else-if="mode === 'delete'" title="删除准星" @close="close">
    <p>确定删除「{{ name }}」吗？删除后无法通过「还原更改」恢复。</p>
    <p v-if="problem" class="error" role="alert">{{ problem }}</p>
    <div class="actions">
      <button class="button" autofocus :disabled="saving" @click="close">取消</button>
      <button class="button confirm-delete" :disabled="saving" @click="remove">
        {{ saving ? '删除中…' : '删除' }}
      </button>
    </div>
  </DialogBox>

  <DialogBox v-else-if="mode" :title="mode === 'edit' ? '编辑准星' : '添加准星'" @close="close">
    <form @submit.prevent="submit">
      <label class="field">准星名称
        <input v-model="name" placeholder="例如：粉色大准星" autofocus :disabled="saving" />
      </label>
      <label class="field">准星代码
        <textarea v-model="code" placeholder="粘贴一条 CS 开头的 46 位代码" rows="2"
          spellcheck="false" :disabled="saving" />
      </label>
      <p v-if="problem" class="error" role="alert">{{ problem }}</p>
      <small v-if="!desktop">浏览器预览仅在当前标签页保存。</small>
      <small v-else-if="mode === 'edit'">按键和武器槽位保持不变。更换代码后，请重新应用到游戏。</small>
      <small v-else>添加后立即保存到准星库，按键绑定保持不变。</small>
      <div class="actions">
        <button class="button" type="button" :disabled="saving" @click="close">取消</button>
        <button class="button primary" type="submit" :disabled="saving">{{ saving ? '保存中…' : mode === 'edit' ? '保存' : '添加' }}</button>
      </div>
    </form>
  </DialogBox>
</template>

<style scoped>
.library { min-width: 0; min-height: 0; display: flex; flex-direction: column; }
.search {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 var(--pad) 10px;
  padding: 0 12px;
  background: var(--hover);
  border-radius: 8px;
  color: var(--muted);
}
.search input { background: transparent; border: 0; padding: 10px 0; flex: 1; outline: 0; }
.search:focus-within { outline: 2px solid var(--primary); }
.library-items { padding: 0 10px 10px; overflow: auto; max-height: max(240px, calc(100vh - 340px)); }
.library-row, .library-item { display: flex; align-items: center; gap: 10px; min-width: 0; border-radius: 10px; }
.library-row { padding-right: 8px; gap: 5px; }
.library-row:hover { background: var(--hover); }
.library-row.active { background: var(--tint); }
.library-item { padding: 14px 0 14px calc(var(--pad) - 10px); flex: 1; text-align: left; }
.tile { display: grid; place-items: center; background: #343842; border-radius: 9px; width: 44px; height: 44px; flex: none; color: white; }
.item-title { display: grid; grid-template-columns: minmax(0, 1fr); gap: 5px; margin-right: auto; min-width: 0; }
.item-title small { font-family: var(--mono); }
.remove:is(:hover, :focus-visible):enabled { color: var(--danger); background: color-mix(in srgb, var(--danger) 10%, transparent); }
.confirm-delete { color: white; background: #c53434; border-color: #b82c2c; }
.confirm-delete:hover:enabled { background: #ae2929; }
</style>
