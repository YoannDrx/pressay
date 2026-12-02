import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { TranslationGuide } from "../../src/components/onboarding/TranslationGuide";
import { changeAppLanguage } from "../../src/i18n";
import { useModelStore } from "../../src/stores/modelStore";
import { useSettingsStore } from "../../src/stores/settingsStore";
import type { AppSettings, ModelInfo } from "../../src/bindings";
import "../../src/App.css";

const scenario = new URLSearchParams(location.search).get("scenario");
Object.assign(window, { __TAURI_OS_PLUGIN_INTERNALS__: { os_type: "macos" } });
const binding = {
  current_binding: "ShiftRight",
  mode_id: scenario === "shortcut" ? null : "translate_to",
};
useSettingsStore.setState({
  isLoading: false,
  settings: {
    bindings: { transcribe_with_post_process: binding },
    translation_target_language: "en",
    selected_language: scenario === "source" ? "en" : "fr",
  } as AppSettings,
});
useModelStore.setState({
  loading: false,
  models:
    scenario === "model"
      ? []
      : [{ is_downloaded: true, supports_translation: true } as ModelInfo],
});

function Exercise() {
  const [open, setOpen] = useState(true);
  return open && <TranslationGuide onDismiss={() => setOpen(false)} />;
}
await changeAppLanguage("fr");
createRoot(document.getElementById("root")!).render(<Exercise />);
