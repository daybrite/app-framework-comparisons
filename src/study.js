import str from './locales/en.json';

const all = (selector) => Array.from(document.querySelectorAll(selector));
const dialog = document.querySelector('dialog');
const toc = document.querySelector('aside details');

if (toc) {
  toc.open = !matchMedia('(max-width: 980px)').matches;
  const links = all('aside a');
  const sections = links.map((a) => document.getElementById(a.hash.slice(1)));
  const highlight = () => {
    const index = sections.findLastIndex((section) => section?.getBoundingClientRect().top < 125);
    const previous = toc.querySelector('[aria-current]');
    if (previous === links[index]) return;
    previous?.removeAttribute('aria-current');
    links[index]?.setAttribute('aria-current', 'location');
  };
  document.addEventListener('scroll', highlight, { passive: true });
  highlight();
}
for (const heading of all('.excerpts p')) {
  const button = document.createElement('button');
  button.textContent = str.copy;
  button.onclick = async () => {
    const code = heading.nextElementSibling.querySelector('code');
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = str.copied;
    } catch {
      const selection = getSelection();
      selection.selectAllChildren(code);
      button.textContent = str.selected;
    }
    setTimeout(() => {
      button.textContent = str.copy;
    }, 1500);
  };
  heading.append(button);
}

if (dialog) {
  const views = document.querySelector('.views');
  const native = views.dataset.platform;
  const other = native === 'ios' ? 'android' : 'ios';
  const modes = {
    native: ['reference', native],
    all: ['reference', native, other],
    day: ['ios', 'android'],
  };
  const photos = dialog.querySelector('.photos');
  const slider = dialog.querySelector('input');
  const toggle = dialog.querySelector('#toggle');
  const modalImages = all('.photos img');
  const platform = dialog.querySelector('#platform');
  const leftLabel = dialog.querySelector('#left-label');
  const rightLabel = dialog.querySelector('#right-label');
  let index = 0;
  let mode = 'native';

  // Keep the original elements so switching views never duplicates an image.
  const pairs = all('table.pair').map((table, i) => {
    const disclosure = table.nextElementSibling;
    const [head, row] = table.rows;
    const columns = {
      reference: [head.cells[0], row.cells[0]],
      [native]: [head.cells[1], row.cells[1]],
      [other]: [document.createElement('th'), document.createElement('td')],
    };
    columns[other][0].textContent = str[other];
    columns[other][1].append(disclosure.querySelector('img'));
    disclosure.remove();
    for (const [key, [, cell]] of Object.entries(columns)) {
      const image = cell.querySelector('img');
      const button = document.createElement('button');
      button.setAttribute('aria-label', str.inspect.replace('{image}', image.alt));
      button.onclick = () => {
        platform.value = key === 'reference' ? native : key;
        show(i);
      };
      image.replaceWith(button);
      button.append(image);
    }
    return { table, head, row, columns };
  });

  function setMode(value) {
    mode = value;
    for (const { head, row, columns } of pairs) {
      head.replaceChildren(...modes[mode].map((key) => columns[key][0]));
      row.replaceChildren(...modes[mode].map((key) => columns[key][1]));
    }
    platform.hidden = mode !== 'all';
    rightLabel.hidden = !platform.hidden;
  }

  const url = new URL(location.href);
  const requested = url.searchParams.get('view');
  const radios = all('.views input');
  const initial = radios.find((input) => input.value === requested) ?? radios[0];
  initial.checked = true;
  setMode(initial.value);
  views.hidden = false;
  views.onchange = (event) => {
    // Earlier tables may change height. Keep the current passage in view.
    const top = views.getBoundingClientRect().bottom;
    const anchor = all('article > *').find((node) => node.getBoundingClientRect().bottom > top);
    const before = anchor?.getBoundingClientRect().top;
    setMode(event.target.value);
    if (anchor) window.scrollBy(0, anchor.getBoundingClientRect().top - before);
    const link = new URL(location.href);
    if (mode === 'native') link.searchParams.delete('view');
    else link.searchParams.set('view', mode);
    history.replaceState(history.state, '', link);
  };

  function resize() {
    const width = dialog.clientWidth - 40;
    const height =
      dialog.clientHeight -
      all('dialog .tools').reduce((sum, row) => sum + row.offsetHeight, 0) -
      28;
    const ratio = modalImages[0].naturalWidth / modalImages[0].naturalHeight;
    if (dialog.classList.contains('overlay') && ratio) {
      photos.style.width = Math.min(width, height * ratio) + 'px';
      photos.style.height = Math.min(height, width / ratio) + 'px';
    } else {
      photos.style.width = photos.style.height = '';
    }
  }
  function split(value) {
    slider.value = value;
    photos.style.setProperty('--split', slider.value + '%');
  }
  function show(i) {
    index = (i + pairs.length) % pairs.length;
    const { table, columns } = pairs[index];
    const [left, right] = mode === 'all' ? ['reference', platform.value] : modes[mode];
    leftLabel.textContent = columns[left][0].textContent;
    rightLabel.textContent = columns[right][0].textContent;
    slider.setAttribute('aria-label', str.reveal.replace('{image}', leftLabel.textContent));
    for (const [pos, key] of [left, right].entries()) {
      const source = columns[key][1].querySelector('img');
      modalImages[pos].src = source.src;
      modalImages[pos].alt = source.alt;
    }
    const heading = Array.from(document.querySelectorAll('article h2'))
      .filter((el) => el.compareDocumentPosition(table) & Node.DOCUMENT_POSITION_FOLLOWING)
      .at(-1);
    dialog.querySelector('h2').textContent =
      index + 1 + ' / ' + pairs.length + '  ·  ' + heading.textContent;
    split(50);
    if (!dialog.open) dialog.showModal();
    resize();
  }
  platform.onchange = () => show(index);
  toggle.onclick = () => {
    const active = dialog.classList.toggle('overlay');
    toggle.setAttribute('aria-pressed', String(active));
    slider.disabled = !active;
    resize();
  };
  slider.oninput = () => split(slider.value);
  photos.onpointerdown = (event) => {
    if (slider.disabled) return;
    photos.setPointerCapture(event.pointerId);
    drag(event);
  };
  function drag(event) {
    if (!photos.hasPointerCapture(event.pointerId)) return;
    const rect = photos.getBoundingClientRect();
    split((100 * (event.clientX - rect.left)) / rect.width);
  }
  photos.onpointermove = drag;
  modalImages[0].onload = resize;
  window.addEventListener('resize', () => {
    if (dialog.open) resize();
  });
  dialog.querySelector('#close').onclick = () => dialog.close();
  dialog.querySelector('#prev').onclick = () => show(index - 1);
  dialog.querySelector('#next').onclick = () => show(index + 1);
  dialog.onkeydown = (event) => {
    if (event.target === slider || event.target === platform) return;
    if (event.key === 'ArrowLeft') show(index - 1);
    if (event.key === 'ArrowRight') show(index + 1);
  };
  dialog.onclick = (event) => {
    if (event.target !== dialog) return;
    const rect = dialog.getBoundingClientRect();
    if (
      event.clientX < rect.left ||
      event.clientX > rect.right ||
      event.clientY < rect.top ||
      event.clientY > rect.bottom
    )
      dialog.close();
  };
}

const filter = document.querySelector('.coverage-filter');
if (filter) {
  const query = filter.querySelector('input');
  const normalize = (text) => text.toLowerCase().replace(/[^a-z0-9]/g, '');
  const sections = all('article h2').map((heading) => {
    const table = heading.nextElementSibling;
    const rows = Array.from(table.querySelectorAll('tbody tr'), (row) => ({
      row,
      value: normalize(heading.textContent + ' ' + row.textContent),
    }));
    return { heading, table, rows, link: document.querySelector('aside a[href="#' + heading.id + '"]') };
  });
  function update() {
    const words = query.value.split(/\s+/).map(normalize);
    let total = 0;
    for (const { heading, table, rows, link } of sections) {
      let visible = 0;
      for (const { row, value } of rows) {
        row.hidden = !words.every((word) => value.includes(word));
        if (!row.hidden) visible++;
      }
      heading.hidden = table.hidden = !visible;
      if (link) link.hidden = !visible;
      total += visible;
    }
    filter.querySelector('[role="status"]').hidden = total > 0;
  }
  query.addEventListener('input', update);
  filter.hidden = false;
  update();
}
