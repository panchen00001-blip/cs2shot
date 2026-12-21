<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { nameOf, decode, library } from '../../crosshair'
import { addCrosshair, desktop } from '../../api/config'
import DialogBox from '../../components/DialogBox.vue'
import Reticle from '../../components/Reticle.vue'
import type { Binding } from '../../types/config'

const props = defineProps<{ codes: string[]; selected: string; bindings: Binding[] }>()
const emit = defineEmits<{ select: [code: string]; bind: [code: string] }>()
const query = ref('')
const filtered = computed(() => props.codes.filter(code =>
  (nameOf(code) + ' ' + code).toLowerCase().includes(query.value.toLowerCase().trim())))

const adding = ref(false)
const saving = ref(false)
const name = ref('')
const code = ref('')
const problem = ref('')

function openForm() {
  name.value = ''
  code.value = ''
  problem.value = ''
  adding.value = true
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
  if (props.codes.includes(value)) {
    problem.value = '这条准星代码已经在库中'
    return
  }
  saving.value = true
  try {
    // 等后端保存成功，再更新下拉框、搜索结果和预览。
    library.value = await addCrosshair(title, value)
    query.value = ''
    emit('select', value)
    adding.value = false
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
      <button class="text-btn" @click="openForm"><Plus :size="16" />添加准星</button>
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
            <strong>{{ nameOf(code) }}</strong>
            <small class="truncate">{{ decode(code) ? code : '无法识别的准星代码' }}</small>
          </span>
          <kbd v-for="item in bindings.filter(b => b.code === code)" :key="item.key">{{ item.key }}</kbd>
        </button>
        <button class="icon-btn" title="绑定到新按键" :aria-label="'绑定 ' + nameOf(code)" @click="emit('bind', code)"><Plus /></button>
      </div>
      <p v-if="!filtered.length" class="empty">{{ query ? '没有匹配的准星' : '点击右上角的「添加准星」录入第一条准星' }}</p>
    </div>
  </section>

  <DialogBox v-if="adding" title="添加准星" @close="!saving && (adding = false)">
    <form @submit.prevent="submit">
      <label class="field">准星名称
        <input v-model="name" placeholder="例如：粉色大准星" autofocus :disabled="saving" />
      </label>
      <label class="field">准星代码
        <textarea v-model="code" placeholder="粘贴一条 CS 开头的 46 位代码" rows="2"
          spellcheck="false" :disabled="saving" />
      </label>
      <p v-if="problem" class="error" role="alert">{{ problem }}</p>
      <small>{{ desktop ? '添加后立即保存到准星库，按键绑定保持不变。' : '浏览器预览仅在当前标签页保存。' }}</small>
      <div class="actions">
        <button class="button" type="button" :disabled="saving" @click="adding = false">取消</button>
        <button class="button primary" type="submit" :disabled="saving">{{ saving ? '保存中…' : '添加' }}</button>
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
.library-row { padding-right: 8px; }
.library-row:hover { background: var(--hover); }
.library-row.active { background: var(--tint); }
.library-item { padding: 14px 0 14px calc(var(--pad) - 10px); flex: 1; text-align: left; }
.tile { display: grid; place-items: center; background: #343842; border-radius: 9px; width: 44px; height: 44px; flex: none; color: white; }
.item-title { display: grid; gap: 5px; margin-right: auto; min-width: 0; }
.item-title small { font-family: var(--mono); }
.library-item kbd ~ kbd { display: none; }
</style>