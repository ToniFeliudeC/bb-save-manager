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

function formatDate(ms) {
  if (!ms) return "";
  return new Date(ms).toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function modal({ title, text = "", input, textarea, select, list, okLabel = "Confirm", danger = false }) {
  const dialog = $("modal");
  const inputEl = $("modal-input");
  const textareaEl = $("modal-textarea");
  const selectEl = $("modal-select");
  const listEl = $("modal-list");
  const okEl = $("modal-ok");
  let picked = null;

  $("modal-title").textContent = title;
  $("modal-text").textContent = text;
  $("modal-text").classList.toggle("hidden", !text);
  inputEl.classList.toggle("hidden", input === undefined);
  inputEl.value = input ?? "";
  textareaEl.classList.toggle("hidden", textarea === undefined);
  textareaEl.value = textarea ?? "";
  selectEl.classList.toggle("hidden", !select);
  selectEl.replaceChildren(
    ...(select || []).map((value) => Object.assign(document.createElement("option"), { value, textContent: value })),
  );
  listEl.classList.toggle("hidden", !list);
  listEl.replaceChildren(
    ...(list || []).map((item) => {
      const li = document.createElement("li");
      const small = document.createElement("small");
      small.textContent = item.sub;
      li.append(small, item.label);
      li.onclick = () => {
        picked = item.value;
        listEl.querySelectorAll("li").forEach((el) => el.classList.toggle("active", el === li));
      };
      li.ondblclick = () => {
        picked = item.value;
        dialog.close("ok");
      };
      return li;
    }),
  );
  okEl.textContent = okLabel;
  okEl.className = danger ? "strong" : "primary";

  return new Promise((resolve) => {
    dialog.onclose = () => {
      if (dialog.returnValue !== "ok") return resolve(null);
      if (input !== undefined) return resolve(inputEl.value.trim() || null);
      if (textarea !== undefined) return resolve(textareaEl.value);
      if (select) return resolve(selectEl.value);
      if (list) return resolve(picked);
      resolve(true);
    };
    dialog.returnValue = "";
    dialog.showModal();
    if (input !== undefined) inputEl.select();
    if (textarea !== undefined) textareaEl.focus();
  });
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

async function detectSaveDir() {
  const candidates = await call("detect_save_dirs");
  if (!candidates.length) {
    toast("No Bloodborne saves found in the usual shadPS4 or bbport places. Pick the folder by hand.", true);
    return;
  }
  const path = await modal({
    title: "Found save folders",
    text: "Pick the folder your game writes to.",
    list: candidates.map((c) => ({
      value: c.path,
      label: c.path,
      sub: `${c.sources.join(" + ")} \u2022 ${formatDate(c.modified)}`,
    })),
    okLabel: "Use folder",
  });
  if (!path) return;
  state.config = await call("set_save_dir", { path });
  renderConfig();
  toast("Save folder set.");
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
  $("btn-detect").onclick = detectSaveDir;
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
