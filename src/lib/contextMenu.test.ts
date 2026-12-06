import { describe, expect, it } from 'vitest'
import { keepsEditMenu } from './contextMenu'

describe('keepsEditMenu', () => {
  it('文本输入保留编辑菜单', () => {
    for (const inputType of ['text', 'search', 'url', 'number', 'password']) {
      expect(keepsEditMenu({ tag: 'INPUT', inputType })).toBe(true)
    }
  })

  it('不承载文本的 input 不保留', () => {
    for (const inputType of [
      'button',
      'checkbox',
      'radio',
      'file',
      'range',
      'color',
      'submit',
      'reset',
      'image',
    ]) {
      expect(keepsEditMenu({ tag: 'INPUT', inputType })).toBe(false)
    }
  })

  it('input 缺 type 时按 text 处理', () => {
    expect(keepsEditMenu({ tag: 'INPUT' })).toBe(true)
  })

  it('input 的 type 大小写不敏感', () => {
    expect(keepsEditMenu({ tag: 'INPUT', inputType: 'CHECKBOX' })).toBe(false)
  })

  it('textarea 保留', () => {
    expect(keepsEditMenu({ tag: 'TEXTAREA' })).toBe(true)
  })

  it('contenteditable 保留', () => {
    expect(keepsEditMenu({ tag: 'DIV', editable: true })).toBe(true)
  })

  it('普通元素不保留', () => {
    expect(keepsEditMenu({ tag: 'DIV' })).toBe(false)
    expect(keepsEditMenu({ tag: 'BUTTON' })).toBe(false)
    expect(keepsEditMenu({ tag: 'A' })).toBe(false)
  })

  it('空目标不保留', () => {
    expect(keepsEditMenu(null)).toBe(false)
  })
})
