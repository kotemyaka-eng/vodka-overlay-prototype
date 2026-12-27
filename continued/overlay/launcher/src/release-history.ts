import { invoke } from '@tauri-apps/api/core'
import { icons } from './controls'
import { getLanguage } from './i18n'
import type releases from './release-history.json'
import { state } from './state'
import { esc } from './ui'
import { newer } from './whats-new'

type Entry = typeof releases[number] & { original?: boolean }

// Lucide icons, distributed under LICENSE-Lucide.
const icon = (path: string) => `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
  stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="${path}"/></svg>`
const historyIcon = icon('M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5M12 7v5l4 2')
const book = icon('M12 7v14M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z')
const arrow = icon('M5 12l7-7 7 7M12 19V5')
const external = icon('M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6')

const title = (ru: boolean) => ru ? 'Что нового' : 'What’s new'
export function releaseHistoryButton(): string {
  const name = title(getLanguage() === 'ru')
  return `<button type="button" class="whatsnew" data-action="show-release-history"
    aria-haspopup="dialog" aria-label="${name}" title="${name}">${historyIcon}<span>${name}</span></button>`
}

// Only the built-in, edited notes use markup. Serve new notes as plain text.
function entries(local: Entry[]): Entry[] {
  const rows = local.filter(row => row.app === 'vc')
  const info = state.updateInfo
  if (info?.updateAvailable && /^[1-9]\d*(?:\.(?:0|[1-9]\d*)){2}$/.test(info.latestVersion)
      && newer(info.latestVersion, state.boot.appVersion) && !rows.some(row => row.version === info.latestVersion)) {
    rows.unshift({
      app: 'vc', version: info.latestVersion, date: '', url: info.releaseUrl, titleRu: info.releaseName,
      titleEn: info.releaseName, ru: '', en: info.notes, brief: false, original: true,
    })
  }
  return rows
}

const shortNames = new Map([
  ['Нативный рендерер', 'Native'],
  ['Вылеты при генерации кадров DLSS', 'Вылеты DLSS'],
  ['Другие изменения с 1.1.1', 'Другие изменения'],
  ['Известная проблема', 'Сбои'],
  ['Что изменится после обновления', 'Обновление'],
  ['Производительность при нехватке VRAM', 'FPS и видеопамять'],
])

function format(text: string): string {
  return esc(text).replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>').replace(/\[([^\]]+)\]\(https?:[^)]+\)/g, '$1').replaceAll('`', '')
}

function releaseArticle(entry: Entry, ru: boolean): string {
  if (entry.original) return `<p class="warning">${icons.info}${ru
    ? 'Перевод пока не готов. Ниже оригинал от разработчиков.'
    : 'Original release notes. Russian translation pending.'}</p><pre lang="en">${esc(entry.en || entry.titleEn)}</pre>`
  const topics: string[] = []
  const body: string[] = []
  const lines = (ru ? entry.ru : entry.en).split('\n').map(line => line.trim()).filter(Boolean)
  for (const [i, line] of lines.entries()) {
    if (line.startsWith('## ')) {
      const label = line.slice(3)
      const id = 'release-part-' + topics.length
      topics.push(`<button data-part="${id}">${format(shortNames.get(label) ?? label)}</button>`)
      body.push(`<h2 id="${id}" tabindex="-1">${format(label)}</h2>`)
    } else if (line.startsWith('|')) {
      const first = !lines[i - 1]?.startsWith('|')
      if (first) body.push('<div class="table-wrap"><table>')
      if (!/^\|[- :|]+$/.test(line)) {
        const cells = line.slice(1).replace(/\|$/, '').split('|').map(cell => cell.trim())
        const tag = first ? 'th' : 'td'
        const selected = cells[0].replaceAll('*', '') === entry.version
        body.push(`<tr class="${selected ? 'latest' : ''}">${cells.map(c => `<${tag}>${format(c)}</${tag}>`).join('')}</tr>`)
      }
      if (!lines[i + 1]?.startsWith('|')) body.push('</table></div>')
    } else if (line.startsWith('- ')) {
      if (!lines[i - 1]?.startsWith('- ')) body.push('<ul>')
      body.push(`<li>${format(line.slice(2))}</li>`)
      if (!lines[i + 1]?.startsWith('- ')) body.push('</ul>')
    } else if (line.startsWith('! ')) {
      body.push(`<p class="warning">${icons.info}<span>${format(line.slice(2))}</span></p>`)
    } else if (line.startsWith('>> ')) {
      body.push(`<details><summary>${ru ? 'Условия теста' : 'Test conditions'}</summary><p>${format(line.slice(3))}</p></details>`)
    } else if (line.startsWith('~ ')) {
      const [metric, ...note] = line.slice(2).split(' / ')
      body.push(`<div class="keyline"><strong>${format(metric)}</strong><span>${format(note.join(' / '))}</span></div>`)
    } else {
      body.push(`<p class="${i === 0 ? 'lede' : ''}">${format(line)}</p>`)
    }
  }
  return (topics.length ? `<div class="topics">${topics.join('')}</div>` : '') + body.join('')
}

export async function showReleaseHistory(): Promise<void> {
  const local = (await import('./release-history.json')).default
  if (document.querySelector('dialog[open]')) return
  const installed = state.boot.appVersion
  const dialog = document.createElement('dialog')
  dialog.className = 'journal'
  dialog.dir = 'ltr'
  dialog.setAttribute('aria-labelledby', 'release-heading')
  let ru = getLanguage() === 'ru'
  const rows = entries(local)
  let selected = rows.find(row => row.version === installed) ?? rows[0]

  function draw(): void {
    const tr = (a: string, b: string) => ru ? a : b
    const dates = new Intl.DateTimeFormat(tr('ru-RU', 'en-GB'), { dateStyle: 'long', timeZone: 'UTC' })
    const date = (row: Entry) => row.date ? dates.format(new Date(row.date)) : ''
    const labels = rows.map((row, i) => {
      const badge = row.version === installed ? icons.check + tr('Установлена', 'Installed')
        : i === 0 && newer(row.version, installed) ? tr('Новая', 'Latest') : ''
      return `<button class="rel" aria-pressed="${row === selected}" data-version="${esc(row.version)}">
        <span>${esc(row.version)}${badge ? `<b>${badge}</b>` : ''}</span><small>${date(row)}</small></button>`
    }).join('')
    dialog.lang = tr('ru', 'en')
    dialog.innerHTML = `<header class="jh">${historyIcon}<strong id="release-heading">${title(ru)}</strong>
      <small>Vodka Continued</small><div class="switcher">
        <button data-note-lang="ru" aria-pressed="${ru}">RU</button><button data-note-lang="en" aria-pressed="${!ru}">EN</button>
      </div><button class="dismiss" aria-label="${tr('Закрыть', 'Close')}">${icons.close}</button></header>
      <div class="versions"><span class="sub">${tr('Версии', 'Versions')}</span>${labels}</div>
      <article class="reader" autofocus tabindex="0" aria-labelledby="release-title">
        <div class="leadtag">${tr('Выпуск', 'Release')} ${esc(selected.version)}${selected.date ? '　·　' + date(selected) : ''}</div>
        <h1 id="release-title">${esc(tr(selected.titleRu, selected.titleEn))}</h1>
        ${releaseArticle(selected, ru)}
      </article>
      <footer class="jf">${book}<span role="status">${tr('По материалам разработчиков', 'From the developers’ release notes')}</span>
        <button class="orig">${tr('Оригинал', 'Original notes')}${external}</button>
        <button data-start>${arrow}${tr('Наверх', 'Back to top')}</button></footer>`
    dialog.querySelector('.rel[aria-pressed=true]')?.scrollIntoView({ block: 'nearest' })
    dialog.querySelector<HTMLElement>('.reader')!.focus({ preventScroll: true })
  }

  dialog.onclick = async event => {
    event.stopPropagation()
    const button = (event.target as Element).closest('button')
    if (event.target === dialog || button?.classList.contains('dismiss')) return dialog.close()
    if (!button) return
    const { version, noteLang, part } = button.dataset
    if (version || noteLang) {
      selected = rows.find(row => row.version === version) ?? selected
      if (noteLang) ru = noteLang === 'ru'
      draw()
    } else if (part || button.hasAttribute('data-start')) {
      const target = dialog.querySelector<HTMLElement>(part ? '#' + part : '.reader')!
      target.focus({ preventScroll: true })
      if (part) target.scrollIntoView({ block: 'start' })
      else target.scrollTo({ top: 0 })
    } else if (button.classList.contains('orig')) {
      try {
        await invoke('open_link', { name: 'release:' + selected.version })
      } catch {
        dialog.querySelector('.jf span')!.textContent = ru ? 'Не удалось открыть оригинал' : 'Could not open original notes'
      }
    }
  }
  dialog.onclose = () => {
    dialog.remove()
    document.querySelector<HTMLElement>('.whatsnew')?.focus({ preventScroll: true })
  }
  document.querySelector('#app')!.append(dialog)
  draw()
  dialog.showModal()
  dialog.querySelector('.rel[aria-pressed=true]')?.scrollIntoView({ block: 'nearest' })
}
