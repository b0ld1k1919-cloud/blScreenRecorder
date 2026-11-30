'use strict';
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

/* ---------- тексты: [русский, английский] ---------- */
const T = {
 source:['Источник','Source'], audio:['Звук','Audio'], video:['Видео','Video'], file:['Файл','File'], keys:['Горячие клавиши','Hotkeys'], output:['Итоговый файл','Output file'], language:['Язык','Language'],
 integrations:['Интеграции','Integrations'], settingsT:['Настройки','Settings'],
 screen:['Весь экран','Full screen'], area:['Область','Area'], window:['Окно','Window'], monitor:['Монитор','Monitor'], fps:['Кадров в секунду','Frame rate'], scale:['Масштаб видео','Video scaling'], cursor:['Показывать курсор','Show cursor'], pickArea:['Выделить область','Select area'], pickWin:['Выбрать окно','Pick window'],
 sys:['Записывать звук системы','Record system audio'], mic:['Записывать микрофон','Record microphone'], sysDev:['Устройство вывода','Output device'], micDev:['Микрофон','Microphone'], defDev:['По умолчанию','Default'],
 container:['Контейнер','Container'], vcodec:['Видеокодек','Video codec'], preset:['Скорость кодирования','Encoder preset'], quality:['Качество (CRF)','Quality (CRF)'], acodec:['Аудиокодек','Audio codec'], bitrate:['Битрейт звука','Audio bitrate'],
 name:['Имя файла','File name'], folder:['Папка','Folder'], choose:['Обзор','Browse'], stamp:['Добавлять дату и время','Add date and time'],
 keyStart:['Старт и пауза','Start and pause'], keyStop:['Остановить и сохранить','Stop and save'], keyOn:['Включить горячие клавиши','Enable hotkeys'],
 start:['Начать запись','Start recording'], stop:['Сохранить запись','Save recording'], pause:['Пауза','Pause'], resume:['Продолжить','Resume'], discard:['Удалить','Discard'],
 ready:['Готово к записи','Ready'], rec:['Идёт запись','Recording'], paused:['На паузе','Paused'], busy:['Подождите','Please wait'],
 size:['Размер','Size'], rate:['Битрейт','Bitrate'], dropped:['Пропущено кадров','Dropped frames'],
 noPreview:['Предпросмотр недоступен','Preview unavailable'],
 wayHint:['Система сама спросит, какой экран или окно показать.','The system asks which screen or window to share.'],
 crfHint:['Меньше значение - выше качество и больше файл.','Lower value means better quality and a larger file.'],
 delTitle:['Удалить запись?','Discard recording?'], delAsk:['Запись будет удалена без возможности восстановления.','The recording will be permanently deleted.'], delYes:['Удалить запись','Discard recording'],
 myProfiles:['Мои профили','My profiles'], presets:['Готовые профили','Preset profiles'], create:['Создать из текущих настроек','Create from current settings'], activate:['Включить','Activate'], active:['Активен','Active'], newProfile:['Новый профиль','New profile'], editProfile:['Название профиля','Profile name'], profName:['Название','Name'], apply:['Сохранить','Save'], saveAsk:['Сохранить изменения?','Save changes?'], revert:['Отмена','Cancel'], delProf:['Удалить профиль?','Delete profile?'], delProfAsk:['Профиль будет удалён без возможности восстановления.','The profile will be permanently deleted.'], delProfYes:['Удалить профиль','Delete profile'], emptyProf:['Своих профилей пока нет.','You have no profiles yet.'],
 pYoutube:['YouTube 1080p','YouTube 1080p'], dYoutube:['Чёткая картинка для загрузки на видеохостинг.','Sharp video for uploading.'],
 pGames:['Игры','Games'], dGames:['Плавная запись с минимальной нагрузкой на процессор.','Smooth capture with low CPU load.'],
 pLesson:['Урок и презентация','Lesson and slides'], dLesson:['Голос с микрофона и разборчивый текст на экране.','Microphone voice and readable on-screen text.'],
 pSmall:['Маленький файл','Small file'], dSmall:['Удобно отправить в мессенджере.','Easy to send in a messenger.'],
 pEdit:['Для монтажа','For editing'], dEdit:['Высокое качество и звук без потерь.','High quality with lossless audio.'],
 pWeb:['Для веба','For the web'], dWeb:['Открытые форматы WebM, VP9 и Opus.','Open formats WebM, VP9 and Opus.'],
 /* сообщения */
 saved:['Запись сохранена','Recording saved'], copied:['Скопировано','Copied'], profDone:['Профиль сохранён','Profile saved'], profDel:['Профиль удалён','Profile deleted'], profOn:['Профиль включён','Profile activated'], emptyName:['Введите название профиля','Enter a profile name'], dirtyFirst:['Сначала сохраните или отмените изменения','Save or cancel your changes first'], noWindow:['Сначала выберите окно','Pick a window first'], noArea:['Сначала выделите область','Select an area first'], clickWin:['Щёлкните по нужному окну','Click the window you need'],
 depsTitle:['Не хватает программ','Missing programs'], depsText:['Без них запись не будет работать полностью. Система сама спросит пароль администратора.','Recording will not fully work without them. The system will ask for the administrator password.'], depsInstall:['Установить','Install'], depsBusy:['Идёт установка. Не закрывайте приложение.','Installing. Do not close the app.'], depsDone:['Программы установлены','Programs installed'],
 e_no_manager:['Не найден менеджер пакетов. Установите программы вручную.','No package manager found. Install the programs manually.'], e_no_pkexec:['Нет системного окна пароля (pkexec). Выполните команду в терминале.','No password prompt (pkexec). Run the command in a terminal.'], e_not_allowed:['Пароль не введён или доступ запрещён.','No password entered or access denied.'], e_install_failed:['Установка не удалась.','Installation failed.'],
 errTitle:['Не получилось','Something went wrong'], e_incompatible:['Контейнер не поддерживает выбранные кодеки.','The container does not support these codecs.'], e_no_ffmpeg:['Не найден FFmpeg.','FFmpeg was not found.'], e_ffmpeg_failed:['FFmpeg не смог начать запись. Проверьте кодек и звуковые устройства.','FFmpeg could not start. Check the codec and audio devices.'], e_bad_folder:['Нет доступа к папке сохранения.','The output folder is not accessible.'], e_area_small:['Область слишком мала.','The area is too small.'], e_empty:['Запись пустая, файл не создан.','Nothing was recorded, no file created.'], e_join_failed:['Не удалось собрать файл. Части записи остались на диске.','Could not assemble the file. The parts are kept on disk.'], e_portal:['Система не дала доступ к экрану.','The system did not grant screen access.'], e_no_xwininfo:['Для выбора окна нужна программа xwininfo (пакет x11-utils).','Picking a window needs xwininfo (package x11-utils).'], e_pick_failed:['Не удалось определить окно.','Could not read the window.'], e_preview:['Предпросмотр недоступен.','Preview unavailable.'], e_hotkeys:['Горячие клавиши заняты другой программой.','Hotkeys are taken by another program.'], e_failed:['Запись прервалась.','Recording was interrupted.'], e_other:['Произошла ошибка.','An error occurred.']
};

/* ---------- настройки и профили ---------- */
const KEYS = ['source','fps','scale','cursor','sys','mic','container','vcodec','preset','crf','acodec','bitrate'];
const S = { source:'screen', monitor:0, fps:30, scale:100, cursor:true, sys:true, mic:false, sysDev:'@DEFAULT_MONITOR@', micDev:'default', container:'MP4', vcodec:'H.264', preset:'superfast', crf:23, acodec:'AAC', bitrate:192, name:'запись', folder:'', stamp:true, keysOn:true };
const pick = o => Object.fromEntries(KEYS.map(k => [k, o[k]]));
const base = pick(S);
const preset = (id, key, icon, o) => ({ id, key, icon, desc:'d' + key.slice(1), data:{ ...base, ...o } });
const PRESETS = [
 preset('youtube','pYoutube','clapperboard',{ crf:21 }),
 preset('games','pGames','gamepad-2',{ preset:'ultrafast', crf:23 }),
 preset('lesson','pLesson','presentation',{ mic:true, preset:'veryfast', crf:24 }),
 preset('small','pSmall','archive',{ fps:25, scale:50, preset:'veryfast', crf:30, bitrate:128 }),
 preset('edit','pEdit','hard-drive',{ container:'MKV', crf:16, acodec:'FLAC' }),
 preset('web','pWeb','share-2',{ container:'WebM', vcodec:'VP9', preset:'ultrafast', crf:31, acodec:'Opus' })
];
let mine = [], activeId = 'youtube', nextId = 1;
let info = { hardware:[], wayland:false, monitors:[], outputs:[], inputs:[], folder:'~' };
let installing = false;
let area = null, picked = null, state = 'idle', busy = false, editing = null, lastFile = '';

const OPT = {
 monitor: () => info.monitors.map((m, i) => [i, `${m.name} (${m.width}×${m.height})`]),
 fps: () => [25,30,60,120].map(v => [v, v]),
 scale: () => [100,75,50].map(v => [v, v + '%']),
 sysDev: () => info.outputs.map(d => [d.id, d.label]),
 micDev: () => info.inputs.map(d => [d.id, d.label]),
 container: () => ['MP4','MKV','WebM','MOV'].map(v => [v, v]),
 vcodec: () => ['H.264','H.265','VP9','AV1', ...info.hardware].map(v => [v, v]),
 preset: () => ['ultrafast','superfast','veryfast','medium','slow'].map(v => [v, v]),
 acodec: () => ['AAC','Opus','Vorbis','MP3','FLAC'].map(v => [v, v]),
 bitrate: () => [128,192,320].map(v => [v, v + ' kbit/s'])
};

/* ---------- компоненты ---------- */
const esc = v => String(v).replace(/[&<>"']/g, c => ({ '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;' }[c]));
const tr = k => `<span class="fit"><span data-lang="ru">${T[k][0]}</span><span data-lang="en">${T[k][1]}</span></span>`;
const hint = k => { const s = l => T[k][l].split(/(?<=\.) /).map(x => '• ' + x).join('<br>'); return `<p class="hint"><span class="fit"><span data-lang="ru">${s(0)}</span><span data-lang="en">${s(1)}</span></span></p>`; };
const ic = (n, c = '') => `<img class="icon ${c}" src="значки/${n}.svg" alt="" aria-hidden="true">`;
const btn = (act, key, icon, extra = '') => `<button type="button" tabindex="-1" class="btn" data-act="${act}" ${extra}>${icon ? ic(icon) : ''}${tr(key)}</button>`;
const sq = (act, icon, label, extra = '') => `<button type="button" tabindex="-1" class="btn square" data-act="${act}" aria-label="${label}" ${extra}>${ic(icon)}</button>`;
const label = (id, value) => { if ((id === 'sysDev' || id === 'micDev') && value === (id === 'sysDev' ? '@DEFAULT_MONITOR@' : 'default')) return tr('defDev'); const o = OPT[id]().find(x => x[0] === value); return esc(o ? o[1] : value); };
const select = (id, key = id) => `<div class="field"><span class="label">${tr(key)}</span><button type="button" tabindex="-1" class="surface" data-select="${id}" data-title="${key}" aria-expanded="false"><span data-value="${id}">${label(id, S[id])}</span>${ic('chevron-down','chev')}</button></div>`;
const input = id => `<div class="field"><label class="label" for="f-${id}">${tr(id)}</label><div class="surface"><input id="f-${id}" data-input="${id}" value="${esc(S[id])}" maxlength="400" autocomplete="off" spellcheck="false"></div></div>`;
const check = (id, key = id) => `<label class="check"><input type="checkbox" tabindex="-1" data-check="${id}" ${S[id] ? 'checked' : ''}><span class="box">${ic('check')}</span>${tr(key)}</label>`;
const card = (key, icon, body) => `<section class="card"><div class="card-head">${ic(icon)}<h2>${tr(key)}</h2></div>${body}</section>`;
const swap = (attr, pairs) => `<span class="fit" ${attr}>${pairs.map(([v, k]) => `<span data-v="${v}">${tr(k)}</span>`).join('')}</span>`;

const $ = s => document.querySelector(s), $$ = s => document.querySelectorAll(s);
const current = () => mine.find(p => p.id === activeId) || PRESETS.find(p => p.id === activeId);
const dirty = () => !!current() && KEYS.some(k => String(current().data[k]) !== String(S[k]));

/* ---------- каркас ---------- */
document.body.innerHTML = `
<header class="topbar"><div class="brand"><span class="logo"><img src="значки/приложение.webp" alt=""></span><span>blScreen</span></div>
 <button type="button" tabindex="-1" class="btn" data-select="lang" aria-expanded="false">${ic('languages')}<span data-value="lang">RU</span>${ic('chevron-down','chev')}</button>
 ${sq('integrations','plug','Интеграции')}${sq('settings','settings','Настройки')}</header>
<main class="console">
 <div class="stack view hero-col">
  <section class="card hero"><div class="preview"><img class="shot" alt=""><span class="none">${tr('noPreview')}</span><span class="tag" data-tag></span></div>
   <div class="row"><span class="status">${swap('data-status', ['ready','rec','paused','busy'].map(v => [v, v]))}</span></div>
   <div class="timer" data-time>00:00:00</div>
   <div class="stats"><div class="stat"><small>${tr('size')}</small><b data-size>0 MB</b></div><div class="stat"><small>${tr('rate')}</small><b data-rate>0 kbit/s</b></div><div class="stat"><small>FPS</small><b data-fpsnow>0</b></div><div class="stat"><small>${tr('dropped')}</small><b data-drop>0</b></div></div>
   <button type="button" tabindex="-1" class="btn big-rec" data-act="record"><span class="rec-dot"></span>${swap('data-reclabel', [['start','start'],['stop','stop']])}</button>
   <div class="row end"><button type="button" tabindex="-1" class="btn" data-act="pause">${ic('pause')}${swap('data-pauselabel', [['pause','pause'],['resume','resume']])}</button>${btn('ask','discard','trash-2')}</div>
  </section>
  ${card('output','folder-open',`<div class="row"><span data-copyable data-path></span>${sq('copy','copy','Копировать')}</div>`)}
 </div>
 <div class="stack view" data-config></div>
 <div class="stack view wide" data-profiles></div>
</main>
<div class="savebar" inert><b>${tr('saveAsk')}</b>${btn('revert','revert','x')}${btn('commit','apply','save')}</div>
<div class="pop" inert></div>
<div class="backdrop" inert><div class="dialog" role="dialog" aria-modal="true" aria-labelledby="dlg-title"><div class="dialog-head"><span data-dlg-icon></span><h2 id="dlg-title"></h2>${sq('close','x','Закрыть')}</div><div class="dialog-body"></div></div></div>
<div class="toast" role="status"></div>`;

function renderConfig() {
 const segment = `<div class="segment">${[['screen','monitor'],['area','scan'],['window','app-window']].map(([k, i]) => btn('source', k, i, `data-arg="${k}" aria-pressed="${S.source === k}"`)).join('')}</div>`;
 const source = info.wayland
  ? `${hint('wayHint')}<div class="grid2">${select('fps')}${select('scale')}</div>${check('cursor')}`
  : `${segment}<div class="grid2">${select('monitor')}${select('fps')}${select('scale')}</div>${check('cursor')}<div class="row end">${btn('pickArea','pickArea','scan')}${btn('pickWin','pickWin','app-window')}</div>`;
 $('[data-config]').innerHTML =
  card('source','monitor', source)
  + card('audio','mic', `${check('sys')}${select('sysDev')}${check('mic')}${select('micDev')}`)
  + card('video','film', `<div class="grid2">${['container','vcodec','preset','acodec','bitrate'].map(k => select(k)).join('')}</div><div class="field"><label class="label" for="crf">${tr('quality')}: <span data-crf>${Number(S.crf)}</span></label><input class="range" id="crf" type="range" min="0" max="51" value="${Number(S.crf)}" tabindex="-1">${hint('crfHint')}</div>`)
  + card('file','folder-open', `<div class="grid2">${input('name')}${input('folder')}</div>${check('stamp')}<div class="row end">${btn('folder','choose','folder-open')}</div>`)
  + card('keys','keyboard', `${check('keysOn','keyOn')}<div class="stats"><div class="stat"><small>${tr('keyStart')}</small><b>Ctrl + Alt + R</b></div><div class="stat"><small>${tr('keyStop')}</small><b>Ctrl + Alt + S</b></div></div>`);
}
const summary = d => esc(`${d.fps} FPS · ${d.scale}% · ${d.container} · ${d.vcodec} · CRF ${d.crf} · ${d.acodec}`);
const activateBtn = id => `<button type="button" tabindex="-1" class="btn" data-act="activate" data-arg="${esc(id)}" aria-pressed="${id === activeId}">${ic(id === activeId ? 'check' : 'play')}<span class="fit"><span class="${id === activeId ? 'off' : ''}">${tr('activate')}</span><span class="${id === activeId ? '' : 'off'}">${tr('active')}</span></span></button>`;
function renderProfiles() {
 const own = mine.map(p => `<article class="profile ${p.id === activeId ? 'is-active' : ''}"><div class="card-head">${ic('sliders-horizontal')}<h3 data-copyable>${esc(p.name)}</h3></div><p class="meta">${summary(p.data)}</p><div class="row end">${activateBtn(p.id)}${sq('rename','pencil','Изменить профиль',`data-arg="${esc(p.id)}" ${p.id === activeId ? '' : 'disabled'}`)}${sq('askProfile','trash-2','Удалить профиль',`data-arg="${esc(p.id)}"`)}</div></article>`).join('');
 const ready = PRESETS.map(p => `<article class="profile ${p.id === activeId ? 'is-active' : ''}"><div class="card-head">${ic(p.icon)}<h3>${tr(p.key)}</h3></div>${hint(p.desc)}<p class="meta">${summary(p.data)}</p><div class="row end">${activateBtn(p.id)}</div></article>`).join('');
 $('[data-profiles]').innerHTML =
  card('myProfiles','user-round', `${own ? `<div class="profiles">${own}</div>` : hint('emptyProf')}<div class="row end">${btn('create','create','plus')}</div>`)
  + card('presets','sliders-horizontal', `<div class="profiles">${ready}</div>`);
}

/* ---------- сохранение на диск ---------- */
let saveTimer;
function persist() {
 clearTimeout(saveTimer);
 saveTimer = setTimeout(() => {
  // Несохранённые правки профиля на диск не попадают: хранятся значения активного профиля.
  const keep = { ...S, ...(current()?.data || {}) };
  invoke('save_state', { json: JSON.stringify({ version:1, lang:document.documentElement.lang, settings:keep, mine, activeId, nextId, area }) }).catch(fail);
 }, 300);
}

/* ---------- состояние экрана ---------- */
const swapShow = (attr, value) => $$(`[${attr}] > [data-v]`).forEach(e => e.classList.toggle('off', e.dataset.v !== value));
const monitor = () => info.monitors[S.monitor] || info.monitors[0] || { x:0, y:0, width:1920, height:1080 };
function target() {
 if (S.source === 'window') return picked;
 if (S.source === 'area') return area && { x:area[0], y:area[1], width:area[2], height:area[3] };
 const m = monitor(); return { x:m.x, y:m.y, width:m.width, height:m.height };
}
function stampNow() {
 const d = new Date(), p = v => String(v).padStart(2, '0');
 return `-${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}_${p(d.getHours())}-${p(d.getMinutes())}-${p(d.getSeconds())}`;
}
function sync() {
 const recording = state !== 'idle';
 document.body.classList.toggle('recording', state === 'rec');
 document.body.classList.toggle('paused', state === 'paused');
 swapShow('data-status', busy ? 'busy' : { idle:'ready', rec:'rec', paused:'paused' }[state]);
 swapShow('data-reclabel', recording ? 'stop' : 'start');
 swapShow('data-pauselabel', state === 'paused' ? 'resume' : 'pause');
 $('[data-act=record]').disabled = busy;
 $$('[data-act=pause],[data-act=ask]').forEach(b => { b.disabled = busy || !recording; });
 $('[data-config]').inert = recording || busy; $('[data-profiles]').inert = recording || busy;
 const d = dirty() && !recording, bar = $('.savebar');
 bar.toggleAttribute('data-open', d); bar.inert = !d; document.body.classList.toggle('dirty', d);
 $$('[data-act=source]').forEach(b => b.setAttribute('aria-pressed', b.dataset.arg === S.source));
 $$('[data-act=pickArea]').forEach(b => { b.disabled = S.source !== 'area'; });
 $$('[data-act=pickWin]').forEach(b => { b.disabled = S.source !== 'window'; });
 const t = info.wayland ? null : target();
 $('[data-tag]').textContent = (t ? `${t.width} × ${t.height} · ` : '') + S.fps + ' FPS';
 const ext = S.container.toLowerCase();
 $('[data-path]').textContent = lastFile || `${S.folder}/${S.name}${S.stamp ? '-ГГГГ-ММ-ДД' : ''}.${ext}`;
}
function showStats(s) {
 const t = [s.seconds / 3600, s.seconds / 60 % 60, s.seconds % 60].map(v => String(Math.floor(v)).padStart(2, '0')).join(':');
 $('[data-time]').textContent = t;
 $('[data-size]').textContent = (s.bytes / 1048576).toFixed(1) + ' MB';
 $('[data-rate]').textContent = Math.round(s.paused ? 0 : s.kbits) + ' kbit/s';
 $('[data-fpsnow]').textContent = Math.round(s.paused ? 0 : s.fps);
 $('[data-drop]').textContent = s.dropped;
}
let shooting = false;
async function refreshPreview() {
 const t = target(), img = $('.shot');
 if (info.wayland || !t) { img.removeAttribute('src'); return; }
 if (shooting || document.hidden) return;
 shooting = true;
 try { img.src = await invoke('preview', { target:t, width:640 }); } catch { img.removeAttribute('src'); }
 shooting = false;
}

/* ---------- список, окно, уведомление ---------- */
const pop = $('.pop'), back = $('.backdrop'), toastEl = $('.toast');
let anchor = null, toastTimer;
function toast(key) { toastEl.innerHTML = tr(key); toastEl.setAttribute('data-open', ''); clearTimeout(toastTimer); toastTimer = setTimeout(() => toastEl.removeAttribute('data-open'), 2200); }
function closePop() { if (!anchor) return; pop.removeAttribute('data-open'); pop.inert = true; anchor.setAttribute('aria-expanded', 'false'); anchor = null; }
function openPop(el) {
 const same = anchor === el; closePop(); if (same) return;
 const id = el.dataset.select, isLang = id === 'lang';
 const items = isLang ? [['ru','Русский','RU'],['en','English','EN']] : OPT[id]().map(([v, l]) => [v, label(id, v), '']);
 const cur = isLang ? document.documentElement.lang : S[id];
 pop.innerHTML = `<div class="pop-head">${ic(isLang ? 'languages' : 'sliders-horizontal')}<h2>${tr(isLang ? 'language' : el.dataset.title)}</h2><button type="button" tabindex="-1" class="btn square small" data-act="closepop" aria-label="Закрыть">${ic('x')}</button></div><div class="pop-list">${items.map(([v, l, c]) => `<button type="button" tabindex="-1" class="btn" data-option="${esc(v)}" aria-pressed="${v === cur}"><span>${l}</span><small>${c}</small></button>`).join('')}</div>`;
 anchor = el; el.setAttribute('aria-expanded', 'true'); pop.inert = false;
 const r = el.getBoundingClientRect(), w = Math.min(Math.max(r.width, 240), innerWidth - 16);
 pop.style.width = w + 'px'; pop.style.left = Math.max(8, Math.min(r.left, innerWidth - w - 8)) + 'px';
 const below = innerHeight - r.bottom - 16, up = below < 220 && r.top > below;
 pop.style.top = up ? 'auto' : r.bottom + 8 + 'px'; pop.style.bottom = up ? innerHeight - r.top + 8 + 'px' : 'auto';
 pop.style.maxHeight = Math.min(340, up ? r.top - 16 : below) + 'px';
 pop.setAttribute('data-open', '');
}
function dialog(key, icon, html = '') { closePop(); $('#dlg-title').innerHTML = tr(key); $('[data-dlg-icon]').innerHTML = ic(icon); $('.dialog-body').innerHTML = html; $('.dialog-body').hidden = !html; back.inert = false; back.setAttribute('data-open', ''); }
function closeDialog() { closePop(); back.removeAttribute('data-open'); back.inert = true; }
function fail(e) {
 const key = 'e_' + (e?.code || 'other');
 dialog('errTitle', 'x', `${hint(T[key] ? key : 'e_other')}${e?.detail ? `<pre class="error-text" data-copyable>${esc(e.detail)}</pre>` : ''}`);
}

/* ---------- запись ---------- */
async function guard(work) {
 if (busy) return;
 busy = true; sync();
 try { await work(); } catch (e) { fail(e); }
 busy = false; sync();
}
const startRec = () => guard(async () => {
 const t = info.wayland ? null : target();
 if (!info.wayland && !t) return toast(S.source === 'window' ? 'noWindow' : 'noArea');
 const settings = { ...S };
 await invoke('start', { settings, target:t, stamp:S.stamp ? stampNow() : '' });
 lastFile = ''; state = 'rec';
});
const stopRec = () => guard(async () => {
 try { lastFile = await invoke('stop'); toast('saved'); } finally { state = 'idle'; refreshPreview(); }
});
const togglePause = () => guard(async () => {
 if (state === 'rec') { await invoke('pause'); state = 'paused'; }
 else if (state === 'paused') { await invoke('resume'); state = 'rec'; }
});
setInterval(async () => {
 if (state === 'idle' || busy) return;
 const s = await invoke('stats');
 if (!s || state === 'idle' || busy) return;
 showStats(s);
 // FFmpeg завершился сам: сохраняем то, что успели записать.
 if (s.failed && !s.paused) { await stopRec(); fail({ code:'failed' }); }
}, 1000);
let lastShot = 0;
addEventListener('focus', () => { if (state === 'idle' && Date.now() - lastShot > 5000) { lastShot = Date.now(); refreshPreview(); } });

/* ---------- профили ---------- */
function use(id) { activeId = id; Object.assign(S, current().data); lastFile = ''; renderConfig(); renderProfiles(); persist(); refreshPreview(); }
function nameDialog(key, icon, value) {
 dialog(key, icon, `<div class="field"><label class="label" for="prof-name">${tr('profName')}</label><div class="surface"><input id="prof-name" maxlength="40" autocomplete="off" spellcheck="false" value="${esc(value)}"></div></div><div class="row end">${btn('saveName','apply','save')}</div>`);
}

/* ---------- недостающие программы ---------- */
function depsDialog() {
 dialog('depsTitle', 'settings', `${hint('depsText')}<div class="stat"><b data-copyable>${esc(info.missing.join(', '))}</b></div>${info.install_command ? `<pre class="error-text" data-copyable>${esc(info.install_command)}</pre>` : ''}<div class="row end">${btn('install','depsInstall','check')}</div>`);
}
async function install() {
 if (installing) return;
 installing = true; dialog('depsTitle', 'settings', hint('depsBusy'));
 try {
  await invoke('install_missing');
  info = { ...info, ...(await invoke('system_info')) };
  closeDialog(); renderConfig(); sync(); refreshPreview();
  if (info.missing.length) depsDialog(); else toast('depsDone');
 } catch (e) { fail(e); }
 installing = false;
}

/* ---------- действия ---------- */
const acts = {
 settings: () => dialog('settingsT', 'settings'),
 integrations: () => dialog('integrations', 'plug'),
 close: closeDialog, closepop: closePop, install,
 source: b => { S.source = b.dataset.arg; lastFile = ''; persist(); refreshPreview(); },
 pickArea: async () => { const m = monitor(); await invoke('open_area', { x:m.x, y:m.y, width:m.width, height:m.height }).catch(fail); },
 pickWin: () => guard(async () => { toast('clickWin'); picked = await invoke('pick_window'); refreshPreview(); }),
 folder: async () => { const path = await invoke('choose_folder'); if (path) { S.folder = path; $('#f-folder').value = path; lastFile = ''; persist(); sync(); } },
 record: () => state === 'idle' ? startRec() : stopRec(),
 pause: togglePause,
 ask: () => dialog('delTitle', 'trash-2', `${hint('delAsk')}<div class="row end">${btn('discard','delYes','trash-2')}</div>`),
 discard: () => { closeDialog(); guard(async () => { await invoke('discard'); state = 'idle'; showStats({ seconds:0, bytes:0, kbits:0, fps:0, dropped:0 }); }); },
 copy: () => navigator.clipboard.writeText($('[data-path]').textContent).then(() => toast('copied'), fail),
 activate: b => { const id = b.dataset.arg; if (id === activeId) return; if (dirty()) return toast('dirtyFirst'); use(id); toast('profOn'); },
 create: () => { editing = null; nameDialog('newProfile', 'plus', ''); },
 rename: b => { editing = b.dataset.arg; nameDialog('editProfile', 'pencil', mine.find(p => p.id === editing).name); },
 saveName: () => {
  const name = $('#prof-name').value.trim();
  if (!name) return toast('emptyName');
  if (editing) mine.find(p => p.id === editing).name = name;
  else { const p = { id:'u' + nextId++, name, data:pick(S) }; mine.push(p); activeId = p.id; }
  persist(); closeDialog(); renderProfiles(); toast('profDone');
 },
 askProfile: b => { editing = b.dataset.arg; dialog('delProf', 'trash-2', `${hint('delProfAsk')}<div class="row end">${btn('delProfile','delProfYes','trash-2')}</div>`); },
 delProfile: () => {
  mine = mine.filter(p => p.id !== editing);
  closeDialog();
  if (activeId === editing) use(PRESETS[0].id); else { renderProfiles(); persist(); }
  toast('profDel');
 },
 revert: () => { Object.assign(S, current().data); renderConfig(); refreshPreview(); },
 commit: () => { const p = mine.find(x => x.id === activeId); if (!p) return acts.create(); p.data = pick(S); persist(); renderProfiles(); toast('profDone'); }
};

function setLang(lang) {
 document.documentElement.lang = lang;
 localStorage.setItem('lang', lang);
 $('[data-value=lang]').textContent = lang.toUpperCase();
 document.title = `${lang === 'en' ? 'Recording' : 'Запись'} / blScreen`;
}
const NUMERIC = ['monitor','fps','scale','bitrate'];
document.addEventListener('click', e => {
 const option = e.target.closest('[data-option]');
 if (option) {
  const id = anchor.dataset.select, raw = option.dataset.option;
  if (id === 'lang') setLang(raw);
  else {
   S[id] = NUMERIC.includes(id) ? Number(raw) : raw; lastFile = '';
   $(`[data-value="${id}"]`).innerHTML = label(id, S[id]);
   if (id === 'monitor') { area = null; refreshPreview(); }
  }
  closePop(); persist(); sync(); return;
 }
 const sel = e.target.closest('[data-select]'); if (sel) return openPop(sel);
 const act = e.target.closest('[data-act]'); if (act) { acts[act.dataset.act](act); sync(); return; }
 if (!e.target.closest('.pop')) closePop();
 if (e.target === back) closeDialog();
});
function hotkeys() { invoke('set_hotkeys', { enabled:S.keysOn }).catch(fail); }
document.addEventListener('change', e => {
 const id = e.target.dataset.check;
 if (!id) return;
 S[id] = e.target.checked; lastFile = '';
 if (id === 'keysOn') hotkeys();
 persist(); sync();
});
document.addEventListener('input', e => {
 if (e.target.dataset.input) S[e.target.dataset.input] = e.target.value;
 else if (e.target.id === 'crf') { S.crf = Number(e.target.value); $('[data-crf]').textContent = S.crf; }
 else return;
 lastFile = ''; persist(); sync();
});
document.addEventListener('scroll', e => { if (!pop.contains(e.target)) closePop(); }, true);
addEventListener('resize', closePop);
/* только мышь и запрет масштаба */
document.addEventListener('keydown', e => {
 if ((e.ctrlKey || e.metaKey) && ['+','-','=','0','r','p'].includes(e.key)) e.preventDefault();
 else if (e.key === 'F5' || (['Enter',' '].includes(e.key) && !e.target.matches('input:not([type=checkbox]):not([type=range])'))) e.preventDefault();
});
document.addEventListener('wheel', e => { if (e.ctrlKey) e.preventDefault(); }, { passive:false });
for (const n of ['gesturestart','dblclick','dragstart']) document.addEventListener(n, e => e.preventDefault());
document.addEventListener('contextmenu', e => { if (!e.target.closest('input,[data-copyable]')) e.preventDefault(); });

/* ---------- запуск ---------- */
(async () => {
 info = { ...info, ...(await invoke('system_info')) };
 let data = {};
 try { data = JSON.parse(await invoke('load_state')) || {}; } catch { /* первый запуск */ }
 for (const key of Object.keys(S)) if (typeof data.settings?.[key] === typeof S[key]) S[key] = data.settings[key];
 const valid = p => p && typeof p.id === 'string' && /^u\d+$/.test(p.id) && typeof p.name === 'string' && p.data;
 mine = Array.isArray(data.mine) ? data.mine.filter(valid).map(p => ({ ...p, data:pick({ ...base, ...p.data }) })) : [];
 nextId = Number(data.nextId) || mine.length + 1;
 activeId = data.activeId; if (!current()) activeId = PRESETS[0].id;
 // Активный профиль задаёт настройки: старые значения готовых профилей не остаются.
 Object.assign(S, current().data);
 if (!S.folder) S.folder = info.folder;
 if (!info.monitors[S.monitor]) S.monitor = 0;
 if (!info.outputs.some(d => d.id === S.sysDev)) S.sysDev = '@DEFAULT_MONITOR@';
 if (!info.inputs.some(d => d.id === S.micDev)) S.micDev = 'default';
 if (Array.isArray(data.area) && data.area.length === 4) area = data.area.map(Number);
 // Первый запуск: язык берётся из системы.
 setLang(['ru','en'].includes(data.lang) ? data.lang : /^(ru|uk|be|kk)/.test(navigator.language) ? 'ru' : 'en');
 renderConfig(); renderProfiles(); sync(); refreshPreview(); hotkeys();
 invoke('hardware_encoders').then(list => {
  info.hardware = list;
  if (S.vcodec.includes(' ') && !list.includes(S.vcodec)) { S.vcodec = 'H.264'; renderConfig(); sync(); }
 });
 if (info.missing.length) depsDialog();
 await listen('area', e => { if (e.payload) { area = e.payload; persist(); sync(); refreshPreview(); } });
 await listen('hotkey', e => {
  if (e.payload === 'stop') { if (state !== 'idle') stopRec(); }
  else if (state === 'idle') startRec(); else togglePause();
 });
})().catch(fail);
