const { invoke } = window.__TAURI__.core;
const { open: openDialog } = window.__TAURI__.dialog;

const $ = (id) => document.getElementById(id);

const state = {
  config: {},
};

function toast(message, isError = false) {
  const el = document.createElement("div");
  el.className = isError ? "toast error" : "toast";
  el.textContent = message;
  $("toasts").append(el);
  setTimeout(() => el.classList.add("fade"), isError ? 5000 : 2600);
  setTimeout(() => el.remove(), isError ? 5600 : 3200);
}

async function call(command, args = {}) {
  try {
    return await invoke(command, args);
  } catch (err) {
    toast(String(err), true);
    throw err;
  }
}

function renderPath(el, value) {
  el.textContent = value || "Not set";
  el.title = value || "";
  el.classList.toggle("unset", !value);
}

function renderConfig() {
  renderPath($("save-dir"), state.config.saveDir);
  renderPath($("library-dir"), state.config.libraryDir);
}

async function pickFolder(current) {
  return openDialog({ directory: true, defaultPath: current || undefined });
}

async function pickSaveDir() {
  const path = await pickFolder(state.config.saveDir);
  if (!path) return;
  state.config = await call("set_save_dir", { path });
  renderConfig();
}

async function pickLibraryDir() {
  const path = await pickFolder(state.config.libraryDir);
  if (!path) return;
  state.config = await call("set_library_dir", { path });
  renderConfig();
}

function openFolder(path) {
  if (path) call("open_folder", { path });
}

function bind() {
  $("btn-pick-save").onclick = pickSaveDir;
  $("btn-pick-library").onclick = pickLibraryDir;
  $("btn-open-save").onclick = () => openFolder(state.config.saveDir);
  $("btn-open-library").onclick = () => openFolder(state.config.libraryDir);
}

async function init() {
  bind();
  state.config = await call("get_config");
  renderConfig();
}

init();
