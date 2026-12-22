'use strict';

const invoke = window.__TAURI__.core.invoke;
const appWindow = window.__TAURI__.window.getCurrentWindow();
const appWebview = window.__TAURI__.webview.getCurrentWebview();

const viewer = document.getElementById('viewer');
const content = document.getElementById('content');
const welcome = document.getElementById('welcome');
const titleText = document.getElementById('titleText');
const contextMenu = document.getElementById('contextMenu');
const message = document.getElementById('message');
const maximizeButton = document.getElementById('maximizeButton');
const themeButton = document.getElementById('themeButton');
const settingsButton = document.getElementById('settingsButton');
const settingsPanel = document.getElementById('settingsPanel');

const MESSAGE_DURATION = 5000;

// Kullanıcı ayarları: { theme, layout }
const settings = window.INITIAL_SETTINGS;
// Açık belge: { path, title, html, modified }
let currentDocument = null;
// Geri dönülecek belgeler: { path, scrollTop }
const backHistory = [];
let messageTimer = 0;

/* ---------------- Mesaj ---------------- */

function hideMessage() {
  message.classList.add('hidden');
}

function showError(error) {
  message.textContent = String(error);
  message.classList.remove('hidden');
  clearTimeout(messageTimer);
  messageTimer = setTimeout(hideMessage, MESSAGE_DURATION);
}

/* ---------------- Belge ---------------- */

// Belgeyi okuyup ekrana basar. Başarılıysa true döner.
async function loadDocument(path, scrollTop) {
  try {
    currentDocument = await invoke('open_document', { path: path });
  } catch (error) {
    showError(error);
    return false;
  }
  // HTML, Rust tarafında zararlı içerikten temizlenmiş gelir
  content.innerHTML = currentDocument.html;
  titleText.textContent = currentDocument.title;
  titleText.title = currentDocument.path;
  welcome.classList.add('hidden');
  hideMessage();
  viewer.scrollTop = scrollTop;
  viewer.focus();
  return true;
}

// Yeni bir belgeye geçer; önceki belge Alt+Sol ile geri açılabilir.
async function openDocument(path) {
  const previousDocument = currentDocument;
  const previousScrollTop = viewer.scrollTop;
  const opened = await loadDocument(path, 0);
  if (opened && previousDocument && previousDocument.path !== currentDocument.path) {
    backHistory.push({ path: previousDocument.path, scrollTop: previousScrollTop });
  }
  return opened;
}

async function goBack() {
  const previous = backHistory.pop();
  if (previous) {
    await loadDocument(previous.path, previous.scrollTop);
  }
}

async function reloadDocument() {
  if (currentDocument) {
    await loadDocument(currentDocument.path, viewer.scrollTop);
  }
}

// Pencereye dönülünce dosya başka programda değiştiyse yeniden yükler.
async function reloadIfChanged() {
  if (!currentDocument) {
    return;
  }
  const checkedDocument = currentDocument;
  const modified = await invoke('document_modified', { path: checkedDocument.path });
  const isSameDocument = checkedDocument === currentDocument;
  if (isSameDocument && modified !== 0 && modified !== checkedDocument.modified) {
    await reloadDocument();
  }
}

async function pickAndOpen() {
  const path = await invoke('pick_file');
  if (path) {
    await openDocument(path);
  }
}

/* ---------------- Bağlantılar ---------------- */

function scrollToHeading(encodedName) {
  let name = encodedName;
  try {
    name = decodeURIComponent(encodedName);
  } catch (error) {
    // Bozuk % kodlaması: adı olduğu gibi ara
  }
  // Rust tarafı belgedeki tüm id'lerin başına "md-" ekler
  const target = document.getElementById('md-' + name) || document.getElementById('md-' + name.toLowerCase());
  if (target) {
    target.scrollIntoView();
  }
}

async function followLink(link) {
  if (link.startsWith('#')) {
    scrollToHeading(link.slice(1));
    return;
  }
  const hasScheme = /^[a-z][a-z0-9+.-]*:/i.test(link);
  if (hasScheme) {
    await invoke('open_external', { url: link });
    return;
  }
  const path = await invoke('resolve_link', { documentPath: currentDocument.path, link: link });
  if (!path) {
    showError('Dosya bulunamadı: ' + link);
    return;
  }
  const opened = await openDocument(path);
  const hashIndex = link.indexOf('#');
  if (opened && hashIndex >= 0) {
    scrollToHeading(link.slice(hashIndex + 1));
  }
}

function handleLinkClick(event) {
  const anchor = event.target.closest('a[href]');
  const isRightClick = event.button === 2;
  if (!anchor || isRightClick) {
    return;
  }
  event.preventDefault();
  followLink(anchor.getAttribute('href')).catch(showError);
}

/* ---------------- Ayarlar ---------------- */

// Ayarları ekrana uygular: tema, sayfa düzeni ve düğmelerin seçili hâli.
function applySettings() {
  document.documentElement.dataset.theme = settings.theme;
  document.documentElement.dataset.layout = settings.layout;

  const isDark = settings.theme === 'dark';
  themeButton.title = isDark ? 'Açık temaya geç' : 'Koyu temaya geç';
  themeButton.firstElementChild.className = isDark ? 'ti ti-sun' : 'ti ti-moon';

  for (const button of settingsPanel.querySelectorAll('.choices button')) {
    const settingName = button.parentElement.dataset.setting;
    const isSelected = settings[settingName] === button.dataset.value;
    button.classList.toggle('selected', isSelected);
  }
}

async function changeSetting(name, value) {
  settings[name] = value;
  applySettings();
  await invoke('save_settings', { settings: settings });
}

function toggleTheme() {
  const newTheme = settings.theme === 'dark' ? 'light' : 'dark';
  changeSetting('theme', newTheme).catch(showError);
}

function toggleSettingsPanel() {
  const isHidden = settingsPanel.classList.toggle('hidden');
  settingsButton.classList.toggle('active', !isHidden);
}

function hideSettingsPanel() {
  settingsPanel.classList.add('hidden');
  settingsButton.classList.remove('active');
}

function handleSettingsClick(event) {
  const button = event.target.closest('.choices button');
  if (!button) {
    return;
  }
  const settingName = button.parentElement.dataset.setting;
  changeSetting(settingName, button.dataset.value).catch(showError);
}

function openDefaultApps() {
  invoke('open_default_apps').catch(showError);
}

/* ---------------- Sağ tık menüsü ---------------- */

function menuButton(command) {
  return contextMenu.querySelector('[data-command="' + command + '"]');
}

function showContextMenu(event) {
  event.preventDefault();
  menuButton('copy').disabled = window.getSelection().isCollapsed;
  menuButton('reload').disabled = currentDocument === null;

  contextMenu.classList.remove('hidden');
  const maxLeft = window.innerWidth - contextMenu.offsetWidth - 4;
  const maxTop = window.innerHeight - contextMenu.offsetHeight - 4;
  contextMenu.style.left = Math.max(0, Math.min(event.clientX, maxLeft)) + 'px';
  contextMenu.style.top = Math.max(0, Math.min(event.clientY, maxTop)) + 'px';
}

function hideContextMenu() {
  contextMenu.classList.add('hidden');
}

async function runCommand(command) {
  switch (command) {
    case 'copy':
      document.execCommand('copy');
      break;
    case 'open':
      await pickAndOpen();
      break;
    case 'reload':
      await reloadDocument();
      break;
  }
}

function handleMenuClick(event) {
  const button = event.target.closest('button');
  if (!button) {
    return;
  }
  hideContextMenu();
  runCommand(button.dataset.command).catch(showError);
}

// Menü tıklaması metin seçimini bozmasın (Kopyala için gerekli)
function keepSelection(event) {
  event.preventDefault();
}

function handleMouseDown(event) {
  if (!contextMenu.contains(event.target)) {
    hideContextMenu();
  }
  if (!settingsPanel.contains(event.target) && !settingsButton.contains(event.target)) {
    hideSettingsPanel();
  }
}

/* ---------------- Klavye ---------------- */

function handleKeyDown(event) {
  const key = event.key.toLowerCase();
  const isReload = key === 'f5' || (event.ctrlKey && key === 'r');
  if (key === 'escape') {
    hideContextMenu();
    hideSettingsPanel();
  } else if (event.ctrlKey && key === 'o') {
    event.preventDefault();
    pickAndOpen().catch(showError);
  } else if (isReload) {
    event.preventDefault();
    reloadDocument();
  } else if (event.altKey && key === 'arrowleft') {
    event.preventDefault();
    goBack();
  }
}

/* ---------------- Pencere ---------------- */

async function updateMaximizeButton() {
  const isMaximized = await appWindow.isMaximized();
  maximizeButton.title = isMaximized ? 'Önceki boyut' : 'Büyüt';
  maximizeButton.firstElementChild.className = isMaximized ? 'ti ti-squares' : 'ti ti-square';
}

function handleDragDrop(event) {
  const type = event.payload.type;
  document.body.classList.toggle('drag-over', type === 'enter' || type === 'over');
  if (type === 'drop' && event.payload.paths.length > 0) {
    openDocument(event.payload.paths[0]);
  }
}

function minimizeWindow() {
  appWindow.minimize();
}

function toggleMaximizeWindow() {
  appWindow.toggleMaximize();
}

function closeWindow() {
  appWindow.close();
}

function handleOpenClick() {
  pickAndOpen().catch(showError);
}

/* ---------------- Başlangıç ---------------- */

function bindEvents() {
  document.getElementById('minimizeButton').addEventListener('click', minimizeWindow);
  document.getElementById('closeButton').addEventListener('click', closeWindow);
  document.getElementById('welcomeOpenButton').addEventListener('click', handleOpenClick);
  maximizeButton.addEventListener('click', toggleMaximizeWindow);
  themeButton.addEventListener('click', toggleTheme);
  settingsButton.addEventListener('click', toggleSettingsPanel);
  settingsPanel.addEventListener('click', handleSettingsClick);
  document.getElementById('defaultAppsButton').addEventListener('click', openDefaultApps);
  content.addEventListener('click', handleLinkClick);
  content.addEventListener('auxclick', handleLinkClick);
  contextMenu.addEventListener('mousedown', keepSelection);
  contextMenu.addEventListener('click', handleMenuClick);
  document.addEventListener('contextmenu', showContextMenu);
  document.addEventListener('mousedown', handleMouseDown);
  document.addEventListener('keydown', handleKeyDown);
  window.addEventListener('blur', hideContextMenu);
  window.addEventListener('focus', reloadIfChanged);
  appWindow.onResized(updateMaximizeButton);
  appWebview.onDragDropEvent(handleDragDrop);
}

async function start() {
  applySettings();
  bindEvents();
  try {
    const startupFile = await invoke('startup_file');
    if (startupFile) {
      await openDocument(startupFile);
    }
  } finally {
    await invoke('show_window');
  }
}

start().catch(showError);
