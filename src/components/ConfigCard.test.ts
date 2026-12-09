// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import ConfigCard from './ConfigCard.vue'
import { defaults } from '../lib/derive'
import { groups, panel } from '../lib/options'
import en from '../locales/en.json'
import zhCN from '../locales/zh-CN.json'

const i18n = createI18n({
  legacy: false,
  locale: 'en',
  fallbackLocale: 'en',
  messages: { en, 'zh-CN': zhCN },
})

const rowCount = Object.values(panel).reduce((total, rows) => total + rows.length, 0)

function mountCard() {
  return mount(ConfigCard, {
    props: {
      layout: null,
      options: {},
      derived: defaults,
      error: null,
      invalid: [],
      focus: null,
    },
    global: { plugins: [i18n] },
  })
}

describe('ConfigCard', () => {
  it('draws every declared row instead of stopping at the first one it cannot build', () => {
    const wrapper = mountCard()
    expect(wrapper.findAll('.group')).toHaveLength(groups.length)
    expect(wrapper.findAll('.row')).toHaveLength(rowCount)
    wrapper.unmount()
  })

  it('gives the template row its drawers once the group is open', async () => {
    const wrapper = mountCard()
    const tabs = wrapper.findAll('[data-key="-o"] .tab')
    expect(tabs.length).toBeGreaterThan(8)

    await tabs[0].trigger('click')
    expect(wrapper.findAll('[data-key="-o"] .pane .block').length).toBeGreaterThan(0)
    wrapper.unmount()
  })
})
