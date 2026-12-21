<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { nameOf, decode } from '../../crosshair'
import Reticle from '../../components/Reticle.vue'
import type { Binding } from '../../types/config'

const props = defineProps<{ codes: string[]; selected: string; bindings: Binding[]; error: string | null }>()
const emit = defineEmits<{ select: [code: string]; bind: [code: string]; file: [] }>()
const query = ref('')
const filtered = computed(() => props.codes.filter(code =>
  (nameOf(code) + ' ' + code).toLowerCase().includes(query.value.toLowerCase().trim())))
</script>

<template>
  <section class="panel library">
    <header class="panel-head">
      <h2>准星库</h2>
      <button class="text-btn" @click="emit('file')">选择文件</button>
    </header>
    <label class="search">
      <Search :size="16" />
      <input type="search" placeholder="搜索名称或准星代码" aria-label="搜索准星" v-model="query" />
    </label>
    <p class="library-note" v-if="error">未能读取准星文件，当前仅显示已绑定的准星。</p>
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
      <p v-if="!filtered.length" class="empty">{{ query ? '没有匹配的准星' : '选择准星文件，或在配置页添加绑定' }}</p>
    </div>
  </section>
</template>

<style scoped>
.library { min-width: 0; min-height: 0; display: flex; flex-direction: column; }
.library-note { margin: 10px var(--pad) 0; font-size: 13px; color: var(--muted); }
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
