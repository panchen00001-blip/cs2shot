// 每行依次为浏览器的 e.code、CS2 绑定名、界面显示的键帽符号。
// 省略第三项时沿用原绑定名。标点按美式键盘的物理位置映射。
const specialKeys: [code: string, bind: string, label?: string][] = [
  ['Space',        'SPACE'],
  ['ArrowUp',      'UPARROW'],
  ['ArrowDown',    'DOWNARROW'],
  ['ArrowLeft',    'LEFTARROW'],
  ['ArrowRight',   'RIGHTARROW'],
  ['ShiftLeft',    'SHIFT'],
  ['ShiftRight',   'RSHIFT'],
  ['Comma',        'scancode54', ','],
  ['Period',       'scancode55', '.'],
  ['Slash',        'scancode56', '/'],
  ['Semicolon',    'scancode51', ';'],
  ['Quote',        'scancode52', "'"],
  ['BracketLeft',  'scancode47', '['],
  ['BracketRight', 'scancode48', ']'],
  ['Backslash',    'scancode49', '\\'],
  ['Minus',        'scancode45', '-'],
  ['Equal',        'scancode46', '='],
  ['Backquote',    'scancode53', '`'],
]

// MouseEvent.button 的中键和右键顺序与 CS2 不同。
const mouseButtons: [button: number, bind: string, label: string][] = [
  [0, 'MOUSE1', '左键'],
  [2, 'MOUSE2', '右键'],
  [1, 'MOUSE3', '中键'],
  [3, 'MOUSE4', '侧键4'],
  [4, 'MOUSE5', '侧键5'],
]

const bindings = new Map<string, string>()
const mouseBindings = new Map<number, string>()
const labels = new Map<string, string>()
for (const [code, bind, label] of specialKeys) {
  bindings.set(code, bind)
  if (label) labels.set(bind.toLowerCase(), label)
}
for (const [button, bind, label] of mouseButtons) {
  mouseBindings.set(button, bind)
  labels.set(bind.toLowerCase(), label)
}
labels.set('mwheelup', '滚轮↑')
labels.set('mwheeldown', '滚轮↓')

export function keyboardBinding(code: string) {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3)
  if (/^Digit[0-9]$/.test(code)) return code.slice(5)
  if (/^F([1-9]|1[0-2])$/.test(code)) return code
  return bindings.get(code)
}

export function mouseBinding(button: number) {
  return mouseBindings.get(button)
}

export function wheelBinding(deltaY: number) {
  if (deltaY < 0) return 'MWHEELUP'
  if (deltaY > 0) return 'MWHEELDOWN'
}

// 只在显示时转换，重复检查、保存和 CFG 导出都使用 CS2 绑定名。
export function keyLabel(key: string) {
  return labels.get(key.toLowerCase()) ?? key
}
