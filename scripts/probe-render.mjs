/**
 * Starts vite, opens the config card in Chromium and reports what each block drawer actually
 * occupies. The unit test already proves the chips reach the DOM; this one answers whether the
 * browser renders the card at all, and where the pane lands when it does.
 */
import { spawn } from 'node:child_process'

const PORT = 5173
const PAGE = `http://127.0.0.1:${PORT}/src/preview/config.html`
const KEYS = ['-o', '-P', '-S', '--sub-langs', '-r', '-R', '--audio-quality']

async function waitFor(url, tries = 60) {
  for (let i = 0; i < tries; i += 1) {
    try {
      const res = await fetch(url)
      if (res.ok) return
    } catch {
      /* not up yet */
    }
    await new Promise((r) => setTimeout(r, 500))
  }
  throw new Error(`vite did not answer on ${url}`)
}

const vite = spawn('npx', ['vite', '--port', String(PORT), '--host', '127.0.0.1', '--strictPort'], {
  stdio: 'ignore',
})

let browser
try {
  await waitFor(PAGE)

  const { chromium } = await import('playwright')
  browser = await chromium.launch({ args: ['--no-sandbox'] })
  const page = await browser.newPage({ viewport: { width: 1024, height: 900 } })
  const problems = []
  page.on('pageerror', (err) => problems.push(`pageerror: ${err}`))
  page.on('console', (msg) => {
    if (msg.type() === 'error') problems.push(`console: ${msg.text()}`)
  })

  const response = await page.goto(PAGE, { waitUntil: 'networkidle' })
  console.log(`goto status=${response?.status()} title=${await page.title()}`)
  await page.waitForTimeout(1500)

  const dump = await page.evaluate(() => {
    const blocks = document.querySelector('.blocks')
    const box = blocks?.getBoundingClientRect()
    return {
      rows: document.querySelectorAll('.row').length,
      blockBoxes: document.querySelectorAll('.blocks').length,
      firstBlocksBox: box ? { x: Math.round(box.x), y: Math.round(box.y), w: Math.round(box.width), h: Math.round(box.height) } : null,
      text: document.body.innerText.replace(/\s+/g, ' ').slice(0, 240),
    }
  })
  console.log(`page ${JSON.stringify(dump)}`)
  if (problems.length) console.log(`problems: ${problems.slice(0, 6).join(' | ')}`)

  for (const key of KEYS) {
    const row = page.locator(`[data-key="${key}"]`)
    if ((await row.count()) === 0) {
      console.log(`[${key}] row missing`)
      continue
    }
    const tabs = row.locator('.tab')
    const total = await tabs.count()
    console.log(`[${key}] tabs=${total}`)
    for (let i = 0; i < total; i += 1) {
      await tabs.nth(i).click()
      await page.waitForTimeout(120)
      const report = await page.evaluate((k) => {
        const pane = document.querySelector(`[data-key="${k}"] .pane`)
        if (!pane) return { pane: 'missing' }
        const box = pane.getBoundingClientRect()
        const style = getComputedStyle(pane)
        const chips = [...pane.children].map((child) => {
          const b = child.getBoundingClientRect()
          const s = getComputedStyle(child)
          return { text: (child.textContent ?? '').trim().slice(0, 16), w: Math.round(b.width), h: Math.round(b.height), color: s.color }
        })
        return {
          pane: {
            x: Math.round(box.x),
            y: Math.round(box.y),
            w: Math.round(box.width),
            h: Math.round(box.height),
            display: style.display,
            visibility: style.visibility,
            opacity: style.opacity,
            background: style.backgroundColor,
          },
          chips,
        }
      }, key)
      console.log(`  #${i} ${JSON.stringify(report)}`)
    }
  }
} finally {
  if (browser) await browser.close()
  vite.kill('SIGTERM')
}
