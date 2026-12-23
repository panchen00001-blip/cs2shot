<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import {
  CheckCircle2, CircleHelp, FolderOpen, Gamepad2, Grid2X2, Keyboard,
  Moon, Play, Sun, Undo2, X,
} from '@lucide/vue'
import { applyConfig, choosePath, desktop, inspectPaths, type ApplyResult } from './api/config'
import { useConfig } from './composables/useConfig'
import { activeCodes, type Binding } from './types/config'
import BindingEditor from './components/BindingEditor.vue'
import DialogBox from './components/DialogBox.vue'
import PreviewPanel from './components/PreviewPanel.vue'
import LibraryView from './views/library/LibraryView.vue'
import SettingsView from './views/settings/SettingsView.vue'
import './style.css'

const { draft, info, codes, invalid, loading, loadError, dirty, load, save, restore, savedConfig, syncCodes } = useConfig()
const page = ref<'settings' | 'library'>('settings')
const dialog = ref<'binding' | 'cycle' | 'path' | 'help' | 'apply' | 'done' | null>(null)
const dark = ref(false)
type Operation = 'save' | 'apply' | 'launch'
const operation = ref<Operation | null>(null)
const busy = computed(() => operation.value !== null)
const applyResult = ref<ApplyResult>({ status: 'written' })
const message = ref('')
const error = ref('')
const selected = ref(0)
const libraryCode = ref('')
const editing = ref(-1)
const path = ref('')
const current = computed(() => {
  if (page.value === 'library') {
    return codes.value.includes(libraryCode.value) ? libraryCode.value : codes.value[0] || ''
  }
  return draft.value.bindings[selected.value]?.code || draft.value.cycle_pool[0] || codes.value[0] || ''
})
const outputCount = computed(() => activeCodes(draft.value).size)
const scriptDir = 'cs2shot'
const switchCommand = `exec ${scriptDir}/switch_crosshair`
const outputDir = computed(() => {
  const root = draft.value.cfg_path.replace(/[\\/]+$/, '')
  return root + (root.includes('\\') ? '\\' : '/') + scriptDir
})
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

function edit(index: number, cycle = false) {
  if (index < 0 && !cycle && !codes.value.length) {
    page.value = 'library'
    notify('请先在准星库添加一条准星')
    return
  }
  editing.value = index
  dialog.value = cycle ? 'cycle' : 'binding'
}

function update(binding: Binding) {
  const list = draft.value.bindings
  selected.value = editing.value < 0 ? list.length : editing.value
  list[selected.value] = binding
  page.value = 'settings'
  close()
}

function updateCycle(key: string, pool: string[]) {
  draft.value.cycle_key = key
  draft.value.cycle_pool = pool
  close()
}

function removeBinding() {
  draft.value.bindings.splice(editing.value, 1)
  selected.value = Math.max(0, Math.min(selected.value, draft.value.bindings.length - 1))
  close()
}

function showPath() {
  path.value = draft.value.cfg_path
  error.value = ''
  dialog.value = 'path'
}

async function browse() {
  try {
    const result = await choosePath()
    if (result) {
      path.value = result
      error.value = ''
    }
  } catch (e) {
    error.value = String(e)
  }
}

async function commitPath() {
  const candidate = path.value.trim()
  try {
    const result = await inspectPaths(candidate)
    if (dialog.value !== 'path' || candidate !== path.value.trim()) return
    if (result.cfg_error) {
      error.value = result.cfg_error
      return
    }
    info.value = result
  } catch (e) {
    error.value = String(e)
    return
  }
  draft.value.cfg_path = candidate
  close()
}

async function persist(action: Operation = 'save') {
  if (busy.value) return
  if (invalid.value) return notify(invalid.value)
  const apply = action !== 'save'
  if (apply && (!desktop || info.value.cfg_error || !outputCount.value)) return
  operation.value = action
  error.value = ''
  let writingGame = false
  try {
    if (dirty.value || !apply) await save()
    if (apply) {
      writingGame = true
      applyResult.value = await applyConfig(draft.value, action === 'launch')
      dialog.value = 'done'
    } else {
      notify(desktop ? '配置已保存' : '配置已保存在当前浏览器标签页')
    }
  } catch (e) {
    const text = (writingGame ? '配置已保存，写入游戏失败。' : '保存失败，请检查配置文件。') + String(e)
    if (apply) error.value = text
    else notify(text)
  } finally {
    operation.value = null
  }
}

function shortcuts(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault()
    if (!document.querySelector('dialog[open]') && dirty.value) persist()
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
        <h2>无法读取配置或准星库</h2>
        <p class="error">{{ loadError }}</p>
        <button class="button" @click="load">重新读取</button>
      </section>
      <template v-else>
        <SettingsView v-if="page === 'settings'" :draft="draft" :selected="selected" :info="info"
          @select="selected = $event" @edit="edit" @path="showPath" @cycle="edit(-1, true)" />
        <LibraryView v-else :codes="codes" :selected="current" :draft="draft" :saved="savedConfig"
          @select="libraryCode = $event" @replace-code="syncCodes" @settings="page = 'settings'" />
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
      :cycle="dialog === 'cycle'" @submit="update" @submit-cycle="updateCycle" @remove="removeBinding" @close="close" />

    <DialogBox v-if="dialog === 'path'" title="游戏 CFG 目录" @close="close">
      <form @submit.prevent="commitPath">
        <ol class="cfg-steps">
          <li>在 Steam 库中右键点击 CS2，选择「管理」→「浏览本地文件」。</li>
          <li>在打开的窗口中依次进入 <strong>game → csgo → cfg</strong>。</li>
          <li>粘贴地址栏中的完整路径<span v-if="desktop">，或点「浏览…」选择该文件夹</span>。</li>
          <li>选到 <code>cfg</code> 即可。应用到游戏时，程序会在其中创建 <code>{{ scriptDir }}</code> 子目录。</li>
        </ol>
        <p class="cfg-example">路径示例（以你的安装位置为准）
          <code>D:\SteamLibrary\steamapps\common\Counter-Strike Global Offensive\game\csgo\cfg</code>
        </p>
        <p v-if="error" class="error" role="alert">{{ error }}</p>
        <p v-else-if="desktop && path && path === draft.cfg_path && info.cfg_error" class="error">{{ info.cfg_error }}</p>
        <p v-else>请勿选择账号目录 <code>730\local\cfg</code>，<code>exec</code> 无法读取这里的脚本。</p>
        <p v-if="!desktop" class="muted">请在桌面应用中选择游戏目录。</p>
        <div class="field">
          <div class="pickers">
            <label for="cfg-path">路径</label>
            <button v-if="desktop" class="text-btn" type="button" @click="browse"><FolderOpen :size="16" />浏览…</button>
          </div>
          <textarea id="cfg-path" v-model="path" spellcheck="false" rows="2" @input="error = ''" />
        </div>
        <div class="actions"><button type="button" class="button" @click="close">取消</button><button class="button primary">确定</button></div>
      </form>
    </DialogBox>

    <DialogBox v-if="dialog === 'help'" title="使用帮助" @close="close">
      <h3>配置按键</h3>
      <p>单击一行查看准星，双击或点铅笔编辑绑定。点「轮换池」单独选择准星并排序，清空轮换键可暂停轮换。</p>
      <h3>准备文件</h3>
      <p>在「文件位置」指定游戏 CFG 目录。准星库中的修改会立即保存，按键和武器槽位保持不变。删除准星前，请先在「按键配置」解除相关绑定、移出轮换池并保存。预览显示静态形状，实际大小以游戏为准。</p>
      <h3>保存与应用</h3>
      <p>按 Ctrl + S 保存配置。在「应用到游戏」中选择「保存并启动 CS2」，Steam 会在本次启动时加载配置。此操作不会修改长期启动选项或 <code>autoexec.cfg</code>。</p>
      <p>脚本保存在 <code>cfg\{{ scriptDir }}</code> 子目录。若 CS2 已在运行，选择「保存并写入」，再在游戏控制台执行 <code>{{ switchCommand }}</code>。移除的旧按键须在游戏内手动恢复。</p>
      <p v-if="!desktop">浏览器仅用于预览。运行 <code>npm run tauri dev</code>，在桌面窗口中操作本地文件。</p>
    </DialogBox>

    <DialogBox v-if="dialog === 'apply'" title="应用到游戏" @close="close">
      <p v-if="!desktop">浏览器无法写入游戏目录。请运行 <code>npm run tauri dev</code>，在弹出的桌面窗口里打开你的实际配置。</p>
      <p v-else-if="invalid || !outputCount">{{ invalid || '请添加按键绑定，或设置轮换键并添加池成员。' }}</p>
      <template v-else-if="info.cfg_error && !busy">
        <p>{{ info.cfg_error }}</p>
        <button class="text-btn" @click="showPath()"><FolderOpen :size="16" />选择目录</button>
      </template>
      <template v-else>
        <p>将保存当前配置，并在以下目录写入 {{ outputCount }} 个准星文件和 <code>switch_crosshair.cfg</code>。仅覆盖该子目录中的同名文件。</p>
        <code class="code-block cfg-location">{{ outputDir }}</code>
        <p>「保存并启动 CS2」会通过 Steam 启动游戏，仅在这次启动时自动加载配置。游戏已打开时，请选「保存并写入」。</p>
        <p class="muted">加载后将重新绑定所选按键，移除的旧按键须在游戏内手动恢复。</p>
        <p v-if="error" role="alert" class="error">{{ error }}</p>
        <div class="actions apply-actions">
          <button class="button" :disabled="busy" @click="close">取消</button>
          <button class="button" :disabled="busy" @click="persist('apply')">{{ operation === 'apply' ? '正在写入…' : '保存并写入' }}</button>
          <button class="button primary" :disabled="busy" @click="persist('launch')">
            <Play :size="15" />{{ operation === 'launch' ? '正在启动…' : '保存并启动 CS2' }}
          </button>
        </div>
      </template>
    </DialogBox>
    <DialogBox v-if="dialog === 'done'" :title="applyResult.status === 'launch_requested' ? '已请求 Steam 启动 CS2' : 'CFG 文件已写入'" @close="close">
      <template v-if="applyResult.status === 'launch_requested'">
        <p>CFG 文件已写入。若 Steam 弹出启动确认，请确认后继续。</p>
        <p class="muted">自动加载仅限本次启动，Steam 启动选项保持不变。</p>
      </template>
      <template v-else>
        <p v-if="applyResult.status === 'launch_skipped'" role="status">{{ applyResult.reason }}</p>
        <p>请在 CS2 控制台执行以下命令，让按键绑定生效。</p>
        <code class="code-block">{{ switchCommand }}</code>
      </template>
      <div class="actions"><button class="button primary" @click="close">完成</button></div>
    </DialogBox>
  </div>
</template>
