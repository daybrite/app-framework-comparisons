import { parseFragment, serialize } from 'parse5';
import { dirname, join } from 'node:path/posix';
import { statSync } from 'node:fs';
import samples from '../scripts/samples.json';

export const base = import.meta.env.BASE_URL.replace(/\/$/, '') + '/';
export const repository = 'https://github.com/daybrite/app-framework-comparisons';
export const pages = {};

// Only editorial Markdown is routed. Build products and vendored libraries
// may contain arbitrary README files and should never become pages.
const rawScreens = import.meta.glob('../Jetnews/JetpackCompose/screenshots/*.png', {
  eager: true,
  query: '?url',
  import: 'default',
});
const docs = import.meta.glob(
  [
    '../README.md',
    '../DAY-*.md',
    '../{Reply,Jetnews,Scrumdinger,Landmarks}/README.md',
    '../{Reply,Jetnews,Scrumdinger,Landmarks}/{Day,SwiftUI,JetpackCompose}/README.md',
    '../MaterialCatalog/README.md',
    '../MaterialCatalog/COVERAGE.md',
    '../MaterialCatalog/PRIORITIES.md',
    '../Reply/PERFORMANCE.md',
    '../Reply/rendering/README.md',
  ],
  { eager: true },
);
for (const [name, module] of Object.entries(docs)) {
  const file = name.slice(3);
  const slug = file
    .replace(/README\.md$|\.md$/i, '')
    .replace(/\/$/, '')
    .toLowerCase();
  pages[file] = { module, slug, href: base + (slug ? slug + '/' : '') };
}

function resolveLink(href, file) {
  if (/^(?:#|\/|[a-z]+:)/i.test(href)) return href;
  const [path, fragment] = href.split('#');
  const target = join(dirname(file), decodeURIComponent(path)).replace(/\/$/, '');
  if (target.startsWith('../')) throw Error(`Link outside repository in ${file}: ${href}`);
  const suffix = fragment ? '#' + fragment : '';
  const page = pages[target] ?? pages[join(target, 'README.md')];
  if (page) return page.href + suffix;
  const stat = statSync(target, { throwIfNoEntry: false });
  if (!stat) throw Error(`Unresolved link in ${file}: ${href}`);
  const pathType = stat.isDirectory() ? 'tree' : 'blob';
  return `${repository}/${pathType}/main/${encodeURI(target)}${suffix}`;
}

function attr(node, name) {
  return node.attrs?.find((a) => a.name === name)?.value;
}
function children(node, tag) {
  return (node.childNodes ?? []).flatMap((n) => (n.tagName === tag ? [n] : children(n, tag)));
}
function text(node) {
  return node.value ?? (node.childNodes ?? []).map(text).join('');
}

// The native pair and its following disclosure also work on GitHub and without JS.
// The viewer can move that third image into the table when the reader asks for it.
function enhance(parent, home) {
  const nodes = parent.childNodes.filter((n) => n.tagName);
  for (const node of nodes) {
    if (node.tagName === 'details') enhance(node, false);
    if (node.tagName !== 'table') continue;
    const count = children(node, 'img').length;
    const kind = home && count ? 'gallery' : count === 2 ? 'pair' : 'data';
    node.attrs.push({ name: 'class', value: kind });
    if (kind === 'pair') {
      children(node, 'th')[0].attrs.push({ name: 'class', value: 'reference' });
    }
    if (kind === 'data') {
      const labels = children(node, 'th').map(text);
      if (labels.length === 5 && labels.at(-1) === 'Android APK') {
        node.attrs.push({ name: 'data-metrics', value: '' });
        for (const row of children(node, 'tr')) {
          for (const [i, cell] of children(row, 'td').entries()) {
            cell.attrs.push({ name: 'data-label', value: labels[i] });
          }
        }
      }
      const box = parseFragment('<div class="scroll-table"></div>').childNodes[0];
      parent.childNodes[parent.childNodes.indexOf(node)] = box;
      box.childNodes = [node];
    }
  }
  const isFile = (n) =>
    n?.tagName === 'p' &&
    /^(SwiftUI|Jetpack Compose|Day) · /.test(text(n)) &&
    children(n, 'a').length;
  for (let i = 0; i + 3 < nodes.length; i++) {
    const [left, a, right, b] = nodes.slice(i, i + 4);
    if (isFile(left) && a.tagName === 'pre' && isFile(right) && b.tagName === 'pre') {
      const box = parseFragment('<div class="excerpts"><div></div><div></div></div>').childNodes[0];
      box.childNodes[0].childNodes = [left, a];
      box.childNodes[1].childNodes = [right, b];
      const start = parent.childNodes.indexOf(left);
      parent.childNodes.splice(start, parent.childNodes.indexOf(b) - start + 1, box);
      i += 3;
    }
  }
}

export function report(file, html) {
  const root = parseFragment(html);
  const home = file === 'README.md';
  const sample = file.split('/')[0];
  const info = samples[sample];
  for (const a of children(root, 'a')) {
    const link = a.attrs.find((a) => a.name === 'href');
    if (link) link.value = resolveLink(link.value, file);
  }
  for (const img of children(root, 'img')) {
    const src = img.attrs.find((a) => a.name === 'src');
    // Upstream readmes also use raw HTML images, outside Astro's image pipeline.
    if (src && !/^(?:https?:|\/)/.test(src.value)) {
      const asset = join(dirname(file), src.value);
      const url = rawScreens['../' + asset];
      if (!url) throw Error('Raw image missing from the site assets: ' + asset);
      src.value = url;
    }
    if (!attr(img, 'loading')) img.attrs.push({ name: 'loading', value: 'lazy' });
  }
  const h1 = children(root, 'h1')[0];
  const title = text(h1);
  root.childNodes.splice(root.childNodes.indexOf(h1), 1);
  const intro = root.childNodes.find((n) => n.tagName);
  const lead = intro?.tagName === 'p' ? serialize(intro) : '';
  const description = lead ? text(intro) : title;
  if (lead) root.childNodes.splice(root.childNodes.indexOf(intro), 1);
  const index = children(root, 'h2').map((h) => ({ id: attr(h, 'id'), name: text(h) }));
  enhance(root, home);
  let firstPair;
  for (const node of root.childNodes) {
    if (node.tagName === 'h2') firstPair = attr(node, 'id');
    if (node.tagName === 'table' && attr(node, 'class') === 'pair') break;
  }
  return { home, title, info, sample, lead, description, index, firstPair, html: serialize(root) };
}
