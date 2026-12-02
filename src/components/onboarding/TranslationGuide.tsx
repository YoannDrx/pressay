import { useTranslation } from "react-i18next";
import { useOsType } from "@/hooks/useOsType";
import { Button } from "../ui/Button";
import { SECOND_DICTATION_BINDING_ID } from "../settings/general/SecondShortcutSettings";
import { useSettings } from "@/hooks/useSettings";
import { useModelStore } from "@/stores/modelStore";
import { navigateToAppSection } from "@/lib/appNavigation";
import { formatKeyCombination } from "@/lib/utils/keyboard";

export function TranslationGuide({ onDismiss }: { onDismiss: () => void }) {
  const { t } = useTranslation();
  const os = useOsType();
  const { settings } = useSettings();
  const { models, loading } = useModelStore();
  const binding = settings?.bindings?.[SECOND_DICTATION_BINDING_ID];
  const installed = models.some(
    (model) => model.is_downloaded && model.supports_translation,
  );
  const configured =
    binding?.mode_id === "translate_to" &&
    binding.current_binding &&
    settings?.translation_target_language === "en";
  const source = settings?.selected_language || "auto";
  const suitableSource = source === "auto" || source === "fr";
  const ready = installed && configured && suitableSource;
  const hint = !installed
    ? "model"
    : !configured
      ? "shortcut"
      : !suitableSource
        ? "source"
        : settings?.push_to_talk
          ? "hold"
          : "try";
  return (
    <section
      className="settings-section-surface p-5 mb-4"
      aria-labelledby="translation-guide-title"
    >
      <h2 className="text-xl font-semibold" id="translation-guide-title">
        {t("translationGuide.title")}
      </h2>
      {settings && !loading && (
        <p className="my-3" role="status">
          {t(`translationGuide.${hint}`, {
            keys: binding?.current_binding
              ? formatKeyCombination(binding.current_binding, os)
              : "",
          })}
        </p>
      )}
      {settings && !loading && ready && (
        <label className="mb-4 block text-sm">
          {t("translationGuide.result")}
          <textarea
            className="signal-input block mt-2 w-full p-3 select-text"
            rows={2}
            spellCheck={false}
            autoCapitalize="off"
          />
        </label>
      )}
      <div className="flex flex-wrap gap-2">
        {settings && !loading && !ready && (
          <Button
            onClick={() =>
              navigateToAppSection(installed ? "general" : "models")
            }
          >
            {t(
              installed
                ? "translationGuide.settings"
                : "translationGuide.models",
            )}
          </Button>
        )}
        <Button variant="secondary" onClick={onDismiss}>
          {t("translationGuide.dismiss")}
        </Button>
      </div>
    </section>
  );
}
