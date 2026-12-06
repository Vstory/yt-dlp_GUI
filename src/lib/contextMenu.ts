/** 不承载文本的 input：没有可复制的选区，右键不该出编辑菜单。 */
const NON_TEXT_INPUTS = new Set([
  'button',
  'checkbox',
  'radio',
  'file',
  'range',
  'color',
  'submit',
  'reset',
  'image',
])

export type EntryFacts = {
  tag: string
  inputType?: string
  editable?: boolean
}

/** 该位置是否该保留系统编辑菜单（剪切 / 复制 / 粘贴 / 全选 / 撤销）。 */
export function keepsEditMenu(facts: EntryFacts | null): boolean {
  if (!facts) return false
  if (facts.tag === 'TEXTAREA') return true
  if (facts.editable) return true
  if (facts.tag !== 'INPUT') return false
  return !NON_TEXT_INPUTS.has((facts.inputType ?? 'text').toLowerCase())
}

/** 生产构建下用来判断是否拦掉 WebView2 的页面菜单（返回 / 刷新 / 另存为 / 打印）。 */
export function opensEditMenu(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null
  if (!el || typeof el.closest !== 'function') return false

  const input = el.closest('input') as HTMLInputElement | null
  if (input) return keepsEditMenu({ tag: 'INPUT', inputType: input.type })

  if (el.closest('textarea')) return keepsEditMenu({ tag: 'TEXTAREA' })

  const editable = el.closest('[contenteditable]')
  if (editable) {
    return keepsEditMenu({
      tag: editable.tagName,
      editable: editable.getAttribute('contenteditable') !== 'false',
    })
  }

  return false
}
