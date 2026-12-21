import { computed, ref, watch } from 'vue'
import { getConfig, inspectPaths, saveConfig } from '../api/config'
import type { Config, PathInfo } from '../types/config'
import { slots, keyError } from '../types/config'
import { decode } from '../crosshair'

export function useConfig() {
  const draft = ref<Config>({ cfg_path: '', crosshairs_file_path: '', cycle_key: '', bindings: [] })
  const saved = ref('')
  const info = ref<PathInfo>({ cfg_exists: false, codes: [], library_error: null })
  const loading = ref(true)
  const loadError = ref('')
  const dirty = computed(() => !!saved.value && JSON.stringify(draft.value) !== saved.value)
  const codes = computed(() => [...new Set([...info.value.codes, ...draft.value.bindings.map(b => b.code)])])
  const invalid = computed(() => {
    const keys = draft.value.cycle_key ? [draft.value.cycle_key] : []
    if (keys.length && keyError(keys[0], [])) return '请检查顺序切换按键'
    for (const [i, item] of draft.value.bindings.entries()) {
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
      saved.value = JSON.stringify(draft.value)
    } catch (e) {
      loadError.value = String(e)
    } finally {
      loading.value = false
    }
  }

  watch([() => draft.value.cfg_path, () => draft.value.crosshairs_file_path, saved],
    async (_, __, onCleanup) => {
      let outdated = false
      onCleanup(() => { outdated = true })
      info.value.cfg_exists = false
      try {
        const result = await inspectPaths(draft.value)
        if (!outdated) info.value = result
      } catch (e) {
        if (!outdated) info.value = { cfg_exists: false, codes: [], library_error: String(e) }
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

  return { draft, info, dirty, codes, invalid, loading, loadError, load, save, restore }
}
