import { invoke } from "@tauri-apps/api/core";
import * as dialog from "@tauri-apps/plugin-dialog";

function Nav({ save, title }) {
  async function back() {
    try {
      const dirty = save ? await invoke("editor_is_dirty") : false;
      if (dirty) {
        const leave = await dialog.ask("You have unsaved changes. Leave without saving?", {
          title: "Unsaved changes",
          kind: "warning",
          okLabel: "Leave",
          cancelLabel: "Stay",
        });
        if (!leave) return;
      }
      await invoke("editor_close");
    } catch (error) {
      console.error(error);
    }
    window.location.href = "index.html";
  }

  async function saveChanges() {
    try {
      await invoke("editor_save");
      await dialog.message("Changes saved to your library.", { title: "Saved" });
    } catch (error) {
      await dialog.message(String(error), { title: "Could not save", kind: "error" });
    }
  }

  return (
    <nav className="nav">
      <button onClick={back}>Back</button>
      <span>{title}</span>
      <button disabled={save == null} onClick={saveChanges}>
        Save
      </button>
    </nav>
  );
}

export default Nav;
