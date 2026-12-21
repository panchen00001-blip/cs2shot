import { invoke, isTauri } from '@tauri-apps/api/core'
import { replaceCode, usesOf, type Config, type Crosshair, type PathInfo } from '../types/config'
import { large, donk } from '../crosshair'

export const desktop = isTauri()

// 普通浏览器没有 Tauri IPC，仅在当前标签页中保留示例配置。
const sample: Config = {
  cfg_path: 'D:\\Steam\\steamapps\\common\\Counter-Strike Global Offensive\\game\\csgo\\cfg',
  cycle_key: 'F8',
  cycle_pool: [],
  bindings: [{ key: '1', slot: 1, code: large }, { key: '2', slot: 2, code: donk }],
}

export async function getConfig(): Promise<Config> {
  if (desktop) return invoke('get_config')
  const saved = sessionStorage.getItem('shot-preview')
  if (!saved) return structuredClone(sample)
  const config: Config = JSON.parse(saved)
  config.cycle_pool ??= []
  return config
}

export async function inspectPaths(cfgPath: string): Promise<PathInfo> {
  if (!desktop) return { cfg_error: null }
  return invoke('inspect_paths', { cfgPath })
}

export function choosePath() {
  return invoke<string | null>('choose_path')
}

export async function getCrosshairs(): Promise<Crosshair[]> {
  if (desktop) return invoke('get_crosshairs')
  const saved = sessionStorage.getItem('shot-library')
  return saved ? JSON.parse(saved) : [
    { name: '粉色大准星', code: large },
    { name: 'donk准星', code: donk },
  ]
}

export async function addCrosshair(name: string, code: string): Promise<Crosshair[]> {
  if (desktop) return invoke('add_crosshair', { name, code })
  const items = await getCrosshairs()
  if (items.some(item => item.code === code)) throw new Error('这条准星代码已经在库中')
  items.push({ name, code })
  sessionStorage.setItem('shot-library', JSON.stringify(items))
  return items
}

export async function updateCrosshair(original: string, replacement: Crosshair): Promise<Crosshair[]> {
  if (desktop) return invoke('update_crosshair', { original, replacement })
  const items = await getCrosshairs()
  const index = items.findIndex(item => item.code === original)
  if (index < 0) throw new Error('找不到这条准星，请重新加载')
  items[index] = replacement

  const config = await getConfig()
  const previous = sessionStorage.getItem('shot-library')
  sessionStorage.setItem('shot-library', JSON.stringify(items))
  try {
    if (original !== replacement.code && usesOf(config, original).length) {
      replaceCode(config, original, replacement.code)
      await saveConfig(config)
    }
  } catch (error) {
    if (previous === null) sessionStorage.removeItem('shot-library')
    else sessionStorage.setItem('shot-library', previous)
    throw error
  }
  return items
}

export async function deleteCrosshair(code: string): Promise<Crosshair[]> {
  if (desktop) return invoke('delete_crosshair', { code })
  const config = await getConfig()
  if (usesOf(config, code).length) throw new Error('请先解除相关绑定或移出轮换池并保存配置')
  const items = (await getCrosshairs()).filter(item => item.code !== code)
  sessionStorage.setItem('shot-library', JSON.stringify(items))
  return items
}

export async function saveConfig(config: Config) {
  if (desktop) await invoke('save_config', { config })
  else sessionStorage.setItem('shot-preview', JSON.stringify(config))
}

export type ApplyResult =
  | { status: 'written' }
  | { status: 'launch_requested' }
  | { status: 'launch_skipped'; reason: string }

export function applyConfig(config: Config, launch = false) {
  return invoke<ApplyResult>('apply_config', { config, launch })
}
