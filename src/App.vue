<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import {
  CheckCircle2, CircleHelp, FolderOpen, Gamepad2, Grid2X2, Keyboard,
  Moon, Sun, Undo2, X,
} from '@lucide/vue'
import { applyConfig, choosePath, desktop } from './api/config'
import { useConfig } from './composables/useConfig'
import type { Binding, PathField } from './types/config'
import BindingEditor from './components/BindingEditor.vue'
import DialogBox from './components/DialogBox.vue'
import PreviewPanel from './components/PreviewPanel.vue'
import LibraryView from './views/library/LibraryView.vue'
import SettingsView from './views/settings/SettingsView.vue'
import './style.css'

const { draft, info, codes, invalid, loading, loadError, dirty, load, save, restore } = useConfig()
const page = ref<'settings' | 'library'>('settings')
const dialog = ref<'binding' | 'cycle' | 'path' | 'help' | 'apply' | 'done' | null>(null)
const dark = ref(false)
const busy = ref(false)
const message = ref('')
const error = ref('')
const selected = ref(0)
const libraryCode = ref('')
const editing = ref(-1)
const initialCode = ref('')
const field = ref<PathField>('cfg_path')
const path = ref('')
const current = computed(() => {
  if (page.value === 'library' && codes.value.includes(libraryCode.value)) return libraryCode.value
  return draft.value.bindings[selected.value]?.code || codes.value[0] || ''
})
const gamePath = computed(() => field.value === 'cfg_path')
const outputCount = computed(() => new Set(draft.value.bindings.map(b => b.code)).size)
let timer: ReturnType<typeof setTimeout>

function notify(text: string) {
  message.value = text
  clearTimeout(timer)
  timer = setTimeout(() => { message.value = '' }, 3000)
}

function close() {
  if (busy.value) return
  dialog.value = null
  error.value = ''
}

function edit(index: number, code = '', cycle = false) {
  editing.value = index
  initialCode.value = code
  dialog.value = cycle ? 'cycle' : 'binding'
}

function update(binding: Binding) {
  if (dialog.value === 'cycle') draft.value.cycle_key = binding.key
  else {
    const list = draft.value.bindings
    selected.value = editing.value < 0 ? list.length : editing.value
    list[selected.value] = binding
    page.value = 'settings'
  }
  close()
}

function removeBinding() {
  draft.value.bindings.splice(editing.value, 1)
  selected.value = Math.max(0, Math.min(selected.value, draft.value.bindings.length - 1))
  close()
}

function showPath(kind: PathField) {
  field.value = kind
  path.value = draft.value[kind]
  error.value = ''
  dialog.value = 'path'
}

async function browse() {
  try {
    const result = await choosePath(field.value)
    if (result) path.value = result
  } catch (e) {
    error.value = String(e)
  }
}

function commitPath() {
  draft.value[field.value] = path.value.trim()
  close()
}

async function persist(apply = false) {
  if (busy.value) return
  if (invalid.value) return notify(invalid.value)
  if (apply && (!desktop || !info.value.cfg_exists || !draft.value.bindings.length)) return
  busy.value = true
  error.value = ''
  let writingGame = false
  try {
    if (dirty.value || !apply) await save()
    if (apply) {
      writingGame = true
      await applyConfig(draft.value)
      dialog.value = 'done'
    } else {
      notify(desktop ? '配置已保存' : '配置已保存在当前浏览器标签页')
    }
  } catch (e) {
    const text = (writingGame ? '配置已保存，写入游戏失败。' : '保存失败，请检查配置文件。') + String(e)
    if (apply) error.value = text
    else notify(text)
  } finally {
    busy.value = false
  }
}

function shortcuts(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault()
    if (!dialog.value && dirty.value) persist()
  }
}

onMounted(() => {
  load()
  window.addEventListener('keydown', shortcuts)
})
onUnmounted(() => {
  window.removeEventListener('keydown', shortcuts)
  clearTimeout(timer)
})
</script>

<template>
  <div class="app" :class="{ dark }">
    <header class="top">
      <div class="wrap top-inner">
        <div class="brand"><img src="/shot.svg" alt="" width="36" height="36" />CS2 Shot</div>
        <nav aria-label="主导航">
          <button :aria-pressed="page === 'settings'" @click="page = 'settings'"><Keyboard />按键配置</button>
          <button :aria-pressed="page === 'library'" @click="libraryCode = current; page = 'library'"><Grid2X2 />准星库</button>
        </nav>
        <div class="tools">
          <button class="icon-btn" :aria-label="dark ? '浅色模式' : '深色模式'" :title="dark ? '浅色模式' : '深色模式'" @click="dark = !dark">
            <Sun v-if="dark" /><Moon v-else />
          </button>
          <button class="icon-btn" aria-label="使用帮助" title="使用帮助" @click="dialog = 'help'"><CircleHelp /></button>
        </div>
      </div>
    </header>

    <main class="workspace wrap" :inert="busy">
      <div v-if="loading" class="empty">正在读取配置…</div>
      <section v-else-if="loadError" class="panel failure">
        <h2>无法读取 data/config.toml</h2>
        <p class="error">{{ loadError }}</p>
        <button class="button" @click="load">重新读取</button>
      </section>
      <template v-else>
        <SettingsView v-if="page === 'settings'" :draft="draft" :selected="selected" :info="info"
          @select="selected = $event" @edit="edit" @path="showPath" @cycle="edit(-1, '', true)" />
        <LibraryView v-else :codes="codes" :selected="current" :bindings="draft.bindings" :error="info.library_error"
          @select="libraryCode = $event" @file="showPath('crosshairs_file_path')" @bind="edit(-1, $event)" />
        <PreviewPanel :code="current" @notify="notify" />
      </template>
    </main>

    <footer v-if="!loading && !loadError">
      <div class="wrap bottom">
        <div class="status" role="status">
          <i v-if="dirty" class="dot"></i>
          <CheckCircle2 v-else :size="16" />
          {{ dirty ? '有未保存的更改' : '配置已保存' }}
          <small v-if="!desktop" title="浏览器中使用示例数据，保存仅限当前标签页">浏览器预览</small>
        </div>
        <button class="reset" :disabled="!dirty || busy" @click="restore(); selected = 0; libraryCode = ''"><Undo2 :size="16" />还原更改</button>
        <button class="button" title="Ctrl + S" :disabled="busy" @click="persist()">保存配置</button>
        <button class="button primary" :disabled="busy" @click="dialog = 'apply'"><Gamepad2 />应用到游戏</button>
      </div>
    </footer>

    <div v-if="message" class="toast" role="status">{{ message }}<button aria-label="关闭提示" @click="message = ''"><X :size="14" /></button></div>

    <BindingEditor v-if="dialog === 'binding' || dialog === 'cycle'" :index="editing" :draft="draft" :codes="codes"
      :cycle="dialog === 'cycle'" :initial="initialCode" @submit="update" @remove="removeBinding" @close="close" />

    <DialogBox v-if="dialog === 'path'" :title="gamePath ? '游戏 CFG 目录' : '准星库文件'" @close="close">
      <form @submit.prevent="commitPath">
        <p class="muted" v-if="gamePath">请选择 CS2 安装位置下的 game\csgo\cfg 文件夹。</p>
        <p class="muted" v-else>每行填写一条准星代码。相对路径以应用的 data 目录为起点。</p>
        <p v-if="!desktop" class="muted">浏览器预览只演示路径编辑，选择本地文件请在桌面应用中操作。</p>
        <label class="field">路径
          <textarea v-model="path" spellcheck="false" rows="3" />
        </label>
        <template v-if="desktop">
          <p v-if="path && path === draft[field] && (gamePath ? !info.cfg_exists : info.library_error)" class="error">
            {{ gamePath ? '找不到此目录，请重新选择。' : '读取失败，' + info.library_error }}
          </p>
          <div class="pickers">
            <button class="text-btn" type="button" @click="browse"><FolderOpen :size="16" />浏览…</button>
            <button v-if="!gamePath" class="text-btn" type="button" @click="path = 'crosshairs.txt'">使用 data 下的 crosshairs.txt</button>
          </div>
        </template>
        <p v-if="error" class="error">{{ error }}</p>
        <div class="actions"><button type="button" class="button" @click="close">取消</button><button class="button primary">确定</button></div>
      </form>
    </DialogBox>

    <DialogBox v-if="dialog === 'help'" title="使用帮助" @close="close">
      <h3>配置按键</h3>
      <p>单击一行查看准星，双击或点铅笔编辑绑定。顺序切换键会循环使用已绑定的不同准星。</p>
      <h3>准备文件</h3>
      <p>在「文件位置」指定游戏 CFG 目录和准星库文件。准星库使用 TXT 文本，每行一条以 CS 开头的 46 位代码。预览显示静态形状，实际大小以游戏为准。</p>
      <h3>保存与应用</h3>
      <p>按 Ctrl + S 保存配置。「应用到游戏」会先保存再生成 CFG 文件，随后在 CS2 控制台执行 <code>exec switch_crosshair</code>。移除的旧按键须在游戏内手动恢复。</p>
      <p v-if="!desktop">浏览器仅用于预览。运行 <code>npm run tauri dev</code>，在桌面窗口中操作本地文件。</p>
    </DialogBox>

    <DialogBox v-if="dialog === 'apply'" title="应用到游戏" @close="close">
      <p v-if="!desktop">浏览器无法写入游戏目录。请运行 <code>npm run tauri dev</code>，在弹出的桌面窗口里打开你的实际配置。</p>
      <p v-else-if="invalid || !draft.bindings.length">{{ invalid || '请先添加一个按键绑定。' }}</p>
      <template v-else-if="!info.cfg_exists">
        <p>找不到游戏 CFG 目录，请先选择 CS2 安装位置下的 game\csgo\cfg 文件夹。</p>
        <button class="text-btn" @click="showPath('cfg_path')"><FolderOpen :size="16" />选择目录</button>
      </template>
      <template v-else>
        <p>将保存当前配置，在以下目录写入 {{ outputCount }} 个准星文件和 <code>switch_crosshair.cfg</code>，覆盖同名文件。</p>
        <code class="code-block">{{ draft.cfg_path }}</code>
        <p class="muted">执行 CFG 会重新绑定所选按键，移除的旧按键须在游戏内手动恢复。</p>
        <p v-if="error" role="alert" class="error">{{ error }}</p>
        <div class="actions">
          <button class="button" :disabled="busy" @click="close">取消</button>
          <button class="button primary" :disabled="busy" @click="persist(true)">{{ busy ? '正在写入…' : '保存并写入' }}</button>
        </div>
      </template>
    </DialogBox>
    <DialogBox v-if="dialog === 'done'" title="CFG 文件已写入" @close="close">
      <p>请在 CS2 控制台执行以下命令，让按键绑定生效。</p>
      <code class="code-block">exec switch_crosshair</code>
      <div class="actions"><button class="button primary" @click="close">完成</button></div>
    </DialogBox>
  </div>
</template>
