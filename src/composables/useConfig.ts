import { computed, ref, watch } from 'vue'
import { getConfig, getCrosshairs, inspectPaths, saveConfig } from '../api/config'
import { slots, keyError, cycleEnabled, replaceCode, type Config, type PathInfo } from '../types/config'
import { decode, library } from '../crosshair'
import { keyLabel } from '../keyNames'

export function useConfig() {
  const draft = ref<Config>({ cfg_path: '', cycle_key: '', cycle_pool: [], bindings: [] })
  const saved = ref('')
  const savedConfig = computed<Config | null>(() => saved.value ? JSON.parse(saved.value) : null)
  const info = ref<PathInfo>({ cfg_error: '正在检查游戏目录…' })
  const loading = ref(true)
  const loadError = ref('')
  const dirty = computed(() => !!saved.value && JSON.stringify(draft.value) !== saved.value)
  const codes = computed(() => library.value.map(item => item.code))
  const invalid = computed(() => {
    const pool = draft.value.cycle_pool
    if (new Set(pool).size !== pool.length) return '轮换池中有重复的准星'
    if (pool.some(code => !codes.value.includes(code) || !decode(code))) {
      return '请在轮换池移除失效的准星'
    }
    const keys = cycleEnabled(draft.value) ? [draft.value.cycle_key] : []
    if (keys.length && keyError(keys[0], [])) return '请检查顺序切换按键'
    for (const [i, item] of draft.value.bindings.entries()) {
      if (!codes.value.includes(item.code)) return '按键 ' + keyLabel(item.key) + ' 的准星不在库中，请重新选择'
      if (keyError(item.key, keys) || !slots[item.slot - 1] || !decode(item.code)) {
        return '请检查第 ' + (i + 1) + ' 条绑定的按键、槽位与准星代码'
      }
      keys.push(item.key)
    }
    return ''
  })

  async function load() {
    loading.value = true
    loadError.value = ''
    try {
      draft.value = await getConfig()
      library.value = await getCrosshairs()
      saved.value = JSON.stringify(draft.value)
    } catch (e) {
      loadError.value = String(e)
    } finally {
      loading.value = false
    }
  }

  watch([() => draft.value.cfg_path, saved],
    async (_, __, onCleanup) => {
      let outdated = false
      onCleanup(() => { outdated = true })
      info.value = { cfg_error: '正在检查游戏目录…' }
      try {
        const result = await inspectPaths(draft.value.cfg_path)
        if (!outdated) info.value = result
      } catch {
        if (!outdated) info.value = { cfg_error: '无法检查游戏目录，请重新选择。' }
      }
    })

  async function save() {
    const snapshot = JSON.stringify(draft.value)
    await saveConfig(JSON.parse(snapshot))
    saved.value = snapshot
  }

  function restore() {
    draft.value = JSON.parse(saved.value)
  }

  // 准星库已保存，分别更新上次保存的配置和草稿，保留其余未保存的修改。
  function syncCodes(original: string, replacement: string) {
    const snapshot: Config = JSON.parse(saved.value)
    replaceCode(snapshot, original, replacement)
    saved.value = JSON.stringify(snapshot)
    replaceCode(draft.value, original, replacement)
  }

  return { draft, info, dirty, codes, invalid, loading, loadError, load, save, restore, savedConfig, syncCodes }
}
