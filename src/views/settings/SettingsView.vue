<script setup lang="ts">
import { ref, watch } from 'vue'
import { CircleAlert, FileText, Folder, Pencil, Plus, Repeat2 } from '@lucide/vue'
import type { Config, PathField, PathInfo } from '../../types/config'
import { slots } from '../../types/config'
import { nameOf } from '../../crosshair'
import Reticle from '../../components/Reticle.vue'
import Weapon from '../../components/Weapon.vue'

const props = defineProps<{ draft: Config; selected: number; info: PathInfo }>()
const bindingList = ref<HTMLDivElement>()
watch([bindingList, () => props.selected], () => {
  const list = bindingList.value
  if (list && list.scrollHeight > list.clientHeight) {
    list.children[props.selected]?.scrollIntoView({ block: 'nearest' })
  }
}, { flush: 'post' })
const emit = defineEmits<{
  select: [index: number]
  edit: [index: number]
  path: [field: PathField]
  cycle: []
}>()
</script>

<template>
  <div class="settings">
    <section class="panel bindings">
      <header class="panel-head">
        <h2>按键绑定</h2>
        <button class="text-btn" @click="emit('edit', -1)"><Plus :size="16" />添加绑定</button>
      </header>
      <div class="columns table-head" aria-hidden="true">
        <span>按键</span><span>武器槽位</span><span>准星</span>
      </div>
      <div class="binding-list" ref="bindingList">
        <div v-for="(binding, i) in draft.bindings" :key="i" class="binding-row" :class="{ active: selected === i }">
          <button class="columns select-row" :aria-pressed="selected === i" @click="emit('select', i)" @dblclick="emit('edit', i)">
            <kbd>{{ binding.key }}</kbd>
            <span class="cell"><Weapon :slot="binding.slot" />{{ slots[binding.slot - 1] || '未知' }}</span>
            <span class="cell"><span class="sample"><Reticle :code="binding.code" /></span><span class="truncate">{{ nameOf(binding.code) }}</span></span>
          </button>
          <button class="icon-btn edit-btn" :aria-label="'编辑按键 ' + binding.key" title="编辑绑定" @click="emit('edit', i)">
            <Pencil :size="16" />
          </button>
        </div>
        <button v-if="!draft.bindings.length" class="empty" @click="emit('edit', -1)">添加第一个按键绑定</button>
      </div>
      <button class="cycle" @click="emit('cycle')">
        <Repeat2 /><span>顺序切换准星</span>
        <kbd v-if="draft.cycle_key">{{ draft.cycle_key }}</kbd><small v-else>未设置</small>
        <Pencil :size="16" />
      </button>
    </section>

    <section class="panel paths">
      <header class="panel-head"><h2>文件位置</h2></header>
      <button class="path" @click="emit('path', 'cfg_path')">
        <Folder />
        <span class="path-text">
          <span>游戏 CFG 目录 <span v-if="!info.cfg_exists && draft.cfg_path" class="warning" title="目录不存在，请重新选择"><CircleAlert :size="14" aria-label="目录不存在" /></span></span>
          <small class="truncate" :title="draft.cfg_path">{{ draft.cfg_path || '请选择 CS2 的 cfg 文件夹' }}</small>
        </span>
        <span class="browse">选择</span>
      </button>
      <button class="path" @click="emit('path', 'crosshairs_file_path')">
        <FileText />
        <span class="path-text">
          <span>准星库文件 <span v-if="info.library_error && draft.crosshairs_file_path" class="warning" :title="info.library_error"><CircleAlert :size="14" aria-label="文件读取失败" /></span></span>
          <small class="truncate" :title="draft.crosshairs_file_path">{{ draft.crosshairs_file_path || '选择保存准星代码的文本文件' }}</small>
        </span>
        <span class="browse">选择</span>
      </button>
    </section>
  </div>
</template>

<style scoped>
.settings { display: flex; flex-direction: column; gap: var(--space); min-width: 0; }
.bindings { display: flex; flex: 1; flex-direction: column; min-height: 0; }
.columns {
  display: grid;
  align-items: center;
  grid-template-columns: 17% 42% minmax(0, 1fr);
  padding-inline: var(--pad) calc(var(--pad) + 36px);
  text-align: left;
  width: 100%;
}
.table-head { color: var(--muted); font-size: 12px; padding-bottom: 10px; }
.table-head > span:first-child { width: 34px; text-align: center; }
.binding-list { flex: 1; overflow: auto; scrollbar-width: thin; }
.binding-row { margin-inline: 10px; position: relative; border-radius: 10px; }
.binding-row:hover { background: var(--hover); }
.binding-row.active { background: var(--tint); }
.binding-list:has(.binding-row:nth-child(3)) .select-row { min-height: clamp(46px, 6.6vh, 60px); }
.select-row {
  padding-inline: calc(var(--pad) - 10px) calc(var(--pad) + 26px);
  min-height: clamp(52px, 8vh, 74px);
  font-weight: 500;
  border-radius: inherit;
}
.cell { display: flex; align-items: center; gap: 12px; margin-right: 6px; }
.sample { width: 20px; display: grid; place-items: center; }
.edit-btn { position: absolute; top: 50%; right: calc(var(--pad) - 18px); transform: translateY(-50%); }
.cycle {
  border-top: 1px solid var(--line);
  margin: 8px var(--pad) 0;
  gap: 12px;
  min-height: clamp(56px, 9vh, 80px);
  font-weight: 500;
}
.cycle span { margin-right: auto; }
.cycle svg, .path > svg { color: var(--icon); }
.cycle svg:last-child { margin-left: 5px; }
.cycle:hover svg, .path:hover > svg { color: var(--primary); }
.paths { padding-bottom: 8px; }
.paths .panel-head { padding-bottom: 0; min-height: calc(var(--head) - 12px); }
.path { gap: 14px; width: calc(100% - 2 * var(--pad)); margin-inline: var(--pad); text-align: left; min-height: clamp(61px, 9.7vh, 85px); }
.path + .path { border-top: 1px solid var(--line); }
.path-text { display: grid; min-width: 0; gap: 4px; margin-right: auto; }
.warning { display: inline-flex; }
.path-text > span { display: flex; align-items: center; gap: 6px; font-weight: 500; }
.path:hover .browse { color: var(--primary); border-color: var(--primary); }
@media (max-width: 940px) and (min-width: 721px), (max-width: 440px) {
  .cell { gap: 6px; font-size: 13px; }
  .sample { width: 16px; }
  .cell :deep(.reticle) { max-width: 16px; max-height: 16px; }
  .columns { grid-template-columns: 18% 42% minmax(0, 1fr); }
  .path { gap: 10px; }
}
@media (max-height: 650px) {
  .select-row { min-height: 49px; }
  .cycle { min-height: 52px; margin-top: 6px; }
  .path { min-height: 56px; }
  .table-head { padding-bottom: 6px; }
}
@media (max-width: 720px) {
  .binding-list { flex: auto; max-height: 230px; }
}
</style>
