// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import VariableBlocks from './VariableBlocks.vue'
import en from '../locales/en.json'
import zhCN from '../locales/zh-CN.json'

const i18n = createI18n({
  legacy: false,
  locale: 'en',
  fallbackLocale: 'en',
  messages: { en, 'zh-CN': zhCN },
})

const KEYS = [
  '-o',
  '-P',
  '-S',
  '--sub-langs',
  '-r',
  '-R',
  '--fragment-retries',
  '--file-access-retries',
  '--throttled-rate',
  '--audio-quality',
  'formatExpr',
] as const

describe('VariableBlocks', () => {
  for (const key of KEYS) {
    it(`${key} lists chips in every drawer`, async () => {
      const wrapper = mount(VariableBlocks, {
        props: { optionKey: key },
        global: { plugins: [i18n] },
      })

      const labels = wrapper.findAll('.tab').map((tab) => tab.text())
      console.log(`[${key}] tabs=${labels.length} ${JSON.stringify(labels)}`)
      expect(labels.length).toBeGreaterThan(0)

      for (let index = 0; index < labels.length; index += 1) {
        await wrapper.findAll('.tab')[index].trigger('click')
        const chips = wrapper.findAll('.pane .block')
        console.log(
          `  [${key}] #${index} "${labels[index]}" pane=${wrapper.find('.pane').exists()} chips=${chips.length} ${JSON.stringify(chips.slice(0, 3).map((chip) => chip.text()))}`,
        )
        expect(chips.length, `${key} drawer "${labels[index]}"`).toBeGreaterThan(0)
      }

      console.log(`[${key}] html=${wrapper.html().slice(0, 500)}`)
    })
  }
})
