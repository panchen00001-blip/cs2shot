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
  bindings: Binding[]
}

export interface PathInfo {
  cfg_exists: boolean
}

export const slots = [
  '主武器', '手枪', '近战武器', '投掷物', '炸弹', '高爆手雷', '闪光弹', '烟雾弹', '诱饵弹', '燃烧弹',
]

export function keyError(key: string, taken: string[]) {
  if (!/^[a-zA-Z0-9_]{1,24}$/.test(key)) return '按键名只能包含英文字母、数字和下划线'
  if (taken.some(k => k.toUpperCase() === key.toUpperCase())) return '这个按键已被使用，请换一个'
  return ''
}