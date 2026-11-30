'use strict';
// Полноэкранный выбор области: снимок экрана на фоне, прямоугольник рисуется мышью.
const { invoke } = window.__TAURI__.core;
const [mx, my, mw, mh] = location.hash.slice(1).split(',').map(Number);
const en = localStorage.getItem('lang') === 'en';
document.body.innerHTML = `<img class="back" alt=""><div class="shade"></div><div class="box-sel"></div>
<div class="tip"><img class="icon" src="значки/scan.svg" alt=""><b>${en ? 'Drag to select the area' : 'Выделите область мышью'}</b><button type="button" tabindex="-1" class="btn square small" aria-label="${en ? 'Close' : 'Закрыть'}"><img class="icon" src="значки/x.svg" alt=""></button></div>`;
const $ = s => document.querySelector(s);
invoke('preview', { target: { x: mx, y: my, width: mw, height: mh }, width: mw })
  .then(src => { $('.back').src = src; }).catch(() => invoke('area_done', { area: null }));
$('.tip button').onclick = () => invoke('area_done', { area: null });
let from = null;
const rect = e => ({ x: Math.min(from.x, e.clientX), y: Math.min(from.y, e.clientY), w: Math.abs(e.clientX - from.x), h: Math.abs(e.clientY - from.y) });
addEventListener('pointerdown', e => { if (e.button === 0 && !e.target.closest('.tip')) { from = { x: e.clientX, y: e.clientY }; $('.shade').hidden = true; } });
addEventListener('pointermove', e => {
  if (!from) return;
  const r = rect(e);
  Object.assign($('.box-sel').style, { display: 'block', left: r.x + 'px', top: r.y + 'px', width: r.w + 'px', height: r.h + 'px' });
});
addEventListener('pointerup', e => {
  if (!from) return;
  const r = rect(e); from = null;
  // Пиксели окна переводятся в пиксели экрана.
  const kx = mw / innerWidth, ky = mh / innerHeight;
  const area = [mx + Math.round(r.x * kx), my + Math.round(r.y * ky), Math.floor(r.w * kx / 2) * 2, Math.floor(r.h * ky / 2) * 2];
  if (area[2] < 16 || area[3] < 16) { $('.box-sel').style.display = 'none'; $('.shade').hidden = false; return; }
  invoke('area_done', { area });
});
addEventListener('contextmenu', e => e.preventDefault());
