import { invoke, isTauri } from '@tauri-apps/api/core'
import type { Config, PathField, PathInfo } from '../types/config'
import { large, donk } from '../crosshair'

export const desktop = isTauri()

// 普通浏览器没有 Tauri IPC，仅在当前标签页中保留示例配置。
const sample: Config = {
  cfg_path: 'D:\\Steam\\steamapps\\common\\Counter-Strike Global Offensive\\game\\csgo\\cfg',
  crosshairs_file_path: 'data\\crosshairs.txt',
  cycle_key: 'F8',
  bindings: [{ key: '1', slot: 1, code: large }, { key: '2', slot: 2, code: donk }],
}

export async function getConfig(): Promise<Config> {
  if (desktop) return invoke('get_config')
  const saved = sessionStorage.getItem('shot-preview')
  return saved ? JSON.parse(saved) : structuredClone(sample)
}

export async function inspectPaths(config: Config): Promise<PathInfo> {
  if (!desktop) return { cfg_exists: true, codes: [large, donk], library_error: null }
  return invoke('inspect_paths', {
    cfgPath: config.cfg_path,
    crosshairsFilePath: config.crosshairs_file_path,
  })
}

export function choosePath(kind: PathField) {
  return invoke<string | null>('choose_path', { kind })
}

export async function saveConfig(config: Config) {
  if (desktop) await invoke('save_config', { config })
  else sessionStorage.setItem('shot-preview', JSON.stringify(config))
}

export function applyConfig(config: Config) {
  return invoke<void>('apply_config', { config })
}
