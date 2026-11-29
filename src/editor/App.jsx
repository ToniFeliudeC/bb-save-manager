import "./App.css";

import { useEffect, useState } from "react";
import Nav from "./components/Nav";
import { HashRouter as Router } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import Main from "./pages/main/Main";
import { ImagesProvider } from "./context/imagesContext";

function App() {
  const [save, setSave] = useState(null);
  const [loading, setLoading] = useState(false);
  const [title, setTitle] = useState("");
  const [error, setError] = useState(null);

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    const group = params.get("group");
    const name = params.get("name");
    const file = params.get("file");
    if (!group || !name || !file) {
      setError("No save was chosen. Go back and pick one in the manager.");
      return;
    }
    setLoading(true);
    invoke("editor_open", { group, name, file })
      .then((parsed) => {
        setSave(parsed);
        setTitle(`${name} \u00b7 ${parsed.username?.string?.replace(/\0/g, "") || file}`);
      })
      .catch((err) => setError(String(err)))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    document.addEventListener("contextmenu", (e) => e.preventDefault());
  }, []);

  useEffect(() => {
    document.addEventListener("keydown", (e) => {
      const { code, ctrlKey } = e;
      if (code === "Equal" && ctrlKey) {
        document.body.style.zoom = Number(document.body.style.zoom) + 0.1;
      } else if (code === "Minus" && ctrlKey) {
        document.body.style.zoom = Number(document.body.style.zoom) - 0.1;
      }
    });
  }, []);

  useEffect(() => {
    updateZoom();

    const scalingQuery = window.matchMedia(`(min-width: 2000px)`);

    function updateZoom() {
      if (window.innerWidth > 2000) {
        document.body.style.zoom = 2;
      } else {
        document.body.style.zoom = 1;
      }
    }

    scalingQuery.addEventListener("change", updateZoom);

    return () => {
      scalingQuery.removeEventListener("change", updateZoom);
    };
  }, []);

  return (
    <div className="App">
      <Router>
        <Nav save={save} title={title} />
        {error ? <p className="editor-error">{error}</p> : null}
        <ImagesProvider>
          <Main save={save} setSave={setSave} loading={loading} />
        </ImagesProvider>
      </Router>
    </div>
  );
}

export default App;
