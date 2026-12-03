import MarkdownIt from 'markdown-it'

const md = new MarkdownIt({ html: false, linkify: true, breaks: true })
type MarkdownItInstance = typeof md

/** [[双链]] 解析为 .wikilink 链接(点击行为由预览容器统一处理)。 */
function wikilinkPlugin(instance: MarkdownItInstance): void {
  instance.inline.ruler.push('wikilink', (state, silent) => {
    const src = state.src
    const pos = state.pos
    if (src.charCodeAt(pos) !== 0x5b || src.charCodeAt(pos + 1) !== 0x5b) return false
    const end = src.indexOf(']]', pos + 2)
    if (end === -1) return false
    const title = src.slice(pos + 2, end).trim()
    if (!title || title.includes('[') || title.includes(']')) return false
    if (!silent) {
      const open = state.push('wikilink_open', 'a', 1)
      open.attrs = [['class', 'wikilink'], ['data-title', title]]
      const text = state.push('text', '', 0)
      text.content = title
      state.push('wikilink_close', 'a', -1)
    }
    state.pos = end + 2
    return true
  })
}

md.use(wikilinkPlugin)

/** 渲染 Markdown;资源图片使用 inkres:// 协议(主进程负责读文件)。 */
export function renderMarkdown(content: string): string {
  return md.render(content ?? '')
}

export const RESOURCE_URL_PREFIX = 'inkres://res/'
