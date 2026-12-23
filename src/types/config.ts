import { keyLabel } from '../keyNames'

export interface Binding {
  key: string
  slot: number
  code: string
}

export interface Crosshair {
  name: string
  code: string
}

export interface Config {
  cfg_path: string
  cycle_key: string
  cycle_pool: string[]
  bindings: Binding[]
}

export function cycleEnabled(config: Config) {
  return !!config.cycle_key && config.cycle_pool.length > 0
}

// 生成文件时只计算实际启用的准星。两处共用同一条代码时只计一次。
export function activeCodes(config: Config) {
  const codes = new Set(config.bindings.map(b => b.code))
  if (cycleEnabled(config)) {
    for (const code of config.cycle_pool) codes.add(code)
  }
  return codes
}

// 删除时要保护所有已保存的引用，包括暂时关闭的轮换池。
export function usesOf(config: Config | null, code: string) {
  if (!config) return []
  const uses = config.bindings.filter(b => b.code === code).map(b => '按键 ' + keyLabel(b.key))
  if (config.cycle_pool.includes(code)) uses.push('轮换池')
  return uses
}

export function replaceCode(config: Config, original: string, replacement: string) {
  config.bindings = config.bindings.map(b => b.code === original ? { ...b, code: replacement } : b)
  config.cycle_pool = config.cycle_pool.map(code => code === original ? replacement : code)
}

export interface PathInfo {
  cfg_error: string | null
}

export const slots = [
  '主武器', '手枪', '近战武器', '投掷物', '炸弹', '高爆手雷', '闪光弹', '烟雾弹', '诱饵弹', '燃烧弹',
]

export function keyError(key: string, taken: string[]) {
  if (!/^[a-zA-Z0-9_]{1,24}$/.test(key)) return '按键名只能包含英文字母、数字和下划线'
  if (taken.some(k => k.toUpperCase() === key.toUpperCase())) return '这个按键已被使用，请换一个'
  return ''
}
