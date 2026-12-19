import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { parse } from 'parse5';

const samples = JSON.parse(readFileSync('scripts/samples.json'));
const measurements = JSON.parse(readFileSync('scripts/measurements.json'));
const base = new URL('https://daybrite.github.io/app-framework-comparisons/');
const pages = new Map();
const refs = [];
const read = (path) => readFileSync(path, 'utf8');
const digest = (path) => createHash('sha256').update(readFileSync(path)).digest('hex');

function walk(node, visit) {
  if (node.tagName) visit(node);
  for (const child of node.childNodes ?? []) walk(child, visit);
}
function content(node) {
  return node.value ?? (node.childNodes ?? []).map(content).join('');
}
const attr = (node, name) => node.attrs.find((a) => a.name === name)?.value;

// Compare the rendered Rust with the linked source, allowing the excerpt to
// omit the indentation of its enclosing function.
function checkDayExcerpt(panel, file) {
  const [caption, pre] = panel.childNodes.filter((n) => n.tagName);
  const link = caption.childNodes.find((n) => n.tagName === 'a');
  const href = attr(link, 'href');
  const match = href.match(/\/blob\/main\/([\w-]+\/Day\/src\/[\w/-]+\.rs)#L(\d+)-L(\d+)$/);
  assert(match, `Day excerpt needs a Rust source range in ${file}: ${href}`);
  const [, source, first, last] = match;
  const lines = read(source).split(/\r?\n/).slice(Number(first) - 1, Number(last));
  assert.equal(lines.length, last - first + 1, `Invalid source range: ${href}`);
  const indent = Math.min(...lines.filter(Boolean).map((line) => line.search(/\S/)));
  const expected = lines.map((line) => line.slice(indent)).join('\n');
  assert.equal(content(pre), expected, `Stale Day excerpt in ${file}: ${href}`);
}

for (const file of readdirSync('dist', { recursive: true })) {
  if (!file.endsWith('index.html')) continue;
  const url = new URL(file.slice(0, -10), base);
  const page = { ids: new Set(), pairs: [], code: 0, images: [], metrics: [] };
  pages.set(url.pathname, page);
  walk(parse(read(join('dist', file))), (node) => {
    const id = attr(node, 'id');
    if (id) {
      assert(!page.ids.has(id), `Duplicate id ${id} in ${file}`);
      page.ids.add(id);
    }
    const path = attr(node, 'href') || attr(node, 'src');
    if (path) refs.push([file, new URL(path, url)]);
    if (node.tagName === 'img' && attr(node, 'src')) page.images.push(attr(node, 'src'));
    if (attr(node, 'data-metrics') !== undefined) {
      for (const row of node.childNodes.find((n) => n.tagName === 'tbody').childNodes) {
        if (row.tagName === 'tr') {
          page.metrics.push(row.childNodes.filter((n) => n.tagName === 'td').map(content));
        }
      }
    }
    if (attr(node, 'class') === 'views') {
      page.platform = attr(node, 'data-platform');
      const choices = [];
      walk(node, (control) => {
        if (control.tagName === 'input' && attr(control, 'type') === 'radio') {
          choices.push([attr(control, 'value'), attr(control, 'checked') !== undefined]);
        }
      });
      assert.deepEqual(choices, [['native', true], ['all', false], ['day', false]]);
    }
    if (attr(node, 'class') === 'excerpts') {
      checkDayExcerpt(node.childNodes[1], file);
      page.code++;
    }
    if (attr(node, 'class') === 'pair') {
      const images = [];
      walk(node, (child) => {
        if (child.tagName === 'img') images.push(attr(child, 'src'));
      });
      assert.equal(images.length, 2, `Expected a native screenshot pair in ${file}`);
      if (file === 'day-layout/index.html') {
        page.pairs.push(images);
        return;
      }
      const siblings = node.parentNode.childNodes;
      const extra = siblings.slice(siblings.indexOf(node) + 1).find((n) => n.tagName);
      assert.equal(extra?.tagName, 'details', `Missing second Day platform in ${file}`);
      assert.equal(attr(extra, 'open'), undefined, `Expanded disclosure in ${file}`);
      walk(extra, (child) => {
        if (child.tagName === 'img') images.push(attr(child, 'src'));
      });
      assert.equal(images.length, 3, `Expected one extra Day image in ${file}`);
      page.pairs.push(images);
    }
  });
}

function asset(url) {
  assert(url.pathname.startsWith(base.pathname), `Missing project base in ${url}`);
  return join('dist', decodeURIComponent(url.pathname.slice(base.pathname.length)));
}
for (const [from, url] of refs) {
  if (url.origin !== base.origin) continue;
  const page = pages.get(url.pathname);
  if (!page)
    assert(!url.pathname.endsWith('/') && existsSync(asset(url)), `Broken link on ${from}: ${url}`);
  if (page && url.hash)
    assert(page.ids.has(decodeURIComponent(url.hash.slice(1))), `Broken anchor on ${from}: ${url}`);
}
function expectedStats(entry) {
  const size = (build) => (build ? (build.bytes / 1048576).toFixed(2) + ' MiB' : '—');
  if (entry.android) assert.deepEqual(entry.android.abis, ['arm64-v8a']);
  return [entry.lines.toLocaleString('en-US'), size(entry.ios), size(entry.android)];
}

// The scaling study pairs the two implementations on the same device and setting.
const scaling = pages.get(base.pathname + 'day-layout/').pairs;
const layoutFiles = readdirSync('layout').filter((name) => name.endsWith('.png'));
assert.equal(scaling.length, 8);
assert.equal(layoutFiles.length, scaling.length * 2);
for (const [i, name] of ['Landmarks', 'Scrumdinger', 'Reply', 'Jetnews'].entries()) {
  for (const [j, size] of ['small', 'large'].entries()) {
    const actual = scaling[2 * i + j].map((url) => digest(asset(new URL(url, base))));
    const expected = [samples[name].reference, 'Day'].map((variant) =>
      digest(join('layout', name + '-' + variant + '-' + size + '.png')),
    );
    assert.deepEqual(actual, expected, 'Unexpected layout pair for ' + name + ' ' + size);
  }
}
const summary = pages.get(base.pathname + 'day-mobile/').metrics;
const gallery = pages.get(base.pathname).images;
assert.equal(gallery.length, Object.keys(samples).length * 3);
assert.equal(summary.length, Object.keys(samples).length * 2);
let count = 0;
for (const [sample, info] of Object.entries(samples)) {
  const path = base.pathname + sample.toLowerCase() + '/';
  const study = pages.get(path);
  assert(
    study && pages.has(path + 'day/') && pages.has(path + info.reference.toLowerCase() + '/'),
    sample,
  );
  assert.equal(study.platform, info.platform, `Wrong default platform in ${sample}`);
  assert.equal(study.metrics.length, 2);
  const ref = info.reference === 'SwiftUI' ? 'SwiftUI' : 'Jetpack Compose';
  for (const variant of [info.reference, 'Day']) {
    const name = variant === 'Day' ? 'Day' : ref;
    const stats = expectedStats(measurements[sample][variant]);
    const local = study.metrics.find(([label]) => label === name);
    const global = summary.find(([app, label]) => app === sample && name === label);
    assert.deepEqual(local?.slice(2), stats, `Stale measurements in ${sample}/${name}`);
    assert.deepEqual(global?.slice(2), stats, `Stale summary for ${sample}/${name}`);
  }
  const images = new Set(study.images.map((src) => digest(asset(new URL(src, base)))));
  // The deployment must contain the exact original evidence, without resampling.
  for (const name of readdirSync(sample + '/screenshots')) {
    if (!/\.(png|webp)$/.test(name)) continue;
    assert(
      images.has(digest(join(sample, 'screenshots', name))),
      `Missing original ${sample}/${name}`,
    );
    count++;
  }
  const [reference, native, other] = study.pairs[0];
  const center = gallery.indexOf(reference);
  assert.equal(center % 3, 1, `Homepage should center the ${sample} reference`);
  assert.deepEqual(
    gallery.slice(center - 1, center + 2),
    info.platform === 'ios' ? [native, reference, other] : [other, reference, native],
    `Wrong homepage screenshot order for ${sample}`,
  );
  // Astro deduplicates identical PNGs, for example a cancelled profile edit.
  // Match each displayed image to its source bytes in screen and platform order.
  assert.equal(study.pairs.length, info.screens.length);
  const files = readdirSync(sample + '/screenshots');
  for (const [index, key] of info.screens.entries()) {
    const other = info.platform === 'android' ? 'ios' : 'android';
    const variants = [info.reference.toLowerCase(), 'day-' + info.platform, 'day-' + other];
    const expected = variants.map((variant) => {
      const name = key + '-' + variant;
      const file = files.find((file) => file === name + '.png' || file === name + '.webp');
      assert(file, `Missing original ${sample}/${name}`);
      return digest(join(sample, 'screenshots', file));
    });
    const actual = study.pairs[index].map((url) => digest(asset(new URL(url, base))));
    assert.deepEqual(actual, expected, `Missing or misordered screenshots ${sample}/${key}`);
  }
  assert(study.code >= info.screens.length, `Missing code pairs for ${sample}`);
}
console.log(`Verified ${pages.size} pages, ${count} original screenshots, ${layoutFiles.length} scaled captures, release figures and internal links.`);
