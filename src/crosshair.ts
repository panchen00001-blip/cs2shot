import { computed, ref } from 'vue'
import type { Crosshair } from './types/config'

export const large = 'CSeECVnJUP3zU24U69cmcCCW22OaH7iZ7quXYosSfj5otX'
export const donk = 'CSjr2Tvz9XsDauwU6euhQBnkOeYv9xSmTSMOnFCMzvMFhF'

// 四个视图共用准星库，名称随库内容更新。
export const library = ref<Crosshair[]>([])
const names = computed(() => new Map(library.value.map(item => [item.code, item.name])))

export function nameOf(code: string) {
  if (!code) return '未选择准星'
  return names.value.get(code) ?? '未入库 · ' + code.slice(-6)
}

// 只取静态预览需要的字段。生成游戏 CFG 由 Rust 的 crosshair.rs 负责。
export function decode(code: string) {
  if (!code.startsWith('CS') || code.length !== 46) return null
  const alphabet = 'ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789'
  let number = 0n
  for (let i = code.length - 1; i >= 2; i--) {
    const index = alphabet.indexOf(code[i])
    if (index < 0) return null
    number = number * 57n + BigInt(index)
  }
  const b = new Uint8Array(32)
  for (let i = 31; i >= 0; i--) {
    b[i] = Number(number & 255n)
    number >>= 8n
  }
  const checksum = b.subarray(1).reduce((sum, v) => sum + v, 0) % 256
  if (number || checksum !== b[0] || b[1] !== 1 || (b[4] & 31) > 9) return null
  const color = (start: number) => '#' + [...b.slice(start, start + 3)]
    .map(value => value.toString(16).padStart(2, '0')).join('').toUpperCase()
  return {
    color: color(5),
    alpha: b[8] / 255,
    length: b[16],
    width: Math.min(32, b[13] & 63),
    gap: Math.max(-3840, Math.min(3840, new DataView(b.buffer).getInt16(14, true))),
    outline: Math.min(2, b[13] >> 6),
    outlineColor: color(9),
    outlineAlpha: b[12] / 255,
    dot: Boolean(b[4] & 64),
    t: Boolean(b[4] & 128),
  }
}