import { useState } from "react";
import { isLanguageCode, type Names } from "../../lib/foodNames";
import type { FoodNames } from "../../lib/types";
import { StringListField, TextField } from "./fields";

/** Languages the form always shows, before the ones the food already has. */
const DEFAULT_LANGUAGES = ["en", "fr"];

interface NamesFieldProps {
  names: Names;
  showUnitLabels: boolean;
  onChange: (names: Names) => void;
}

export function NamesField({ names, showUnitLabels, onChange }: NamesFieldProps) {
  const [newLanguage, setNewLanguage] = useState("");

  const languages = [
    ...DEFAULT_LANGUAGES,
    ...Object.keys(names).filter((lang) => !DEFAULT_LANGUAGES.includes(lang)),
  ];
  const code = newLanguage.trim().toLowerCase();
  const canAdd = isLanguageCode(code) && !languages.includes(code);

  const patch = (lang: string, change: Partial<FoodNames>) =>
    onChange({ ...names, [lang]: { ...(names[lang] ?? { name: "" }), ...change } });

  const addLanguage = () => {
    patch(code, {});
    setNewLanguage("");
  };

  return (
    <section className="space-y-3">
      {languages.map((lang) => {
        const entry = names[lang];
        const suffix = `(${lang.toUpperCase()})`;
        return (
          <fieldset
            key={lang}
            className="grid grid-cols-2 gap-x-6 gap-y-4 p-3 rounded border border-[var(--color-border)]"
          >
            <TextField
              label={`Name ${suffix}`}
              value={entry?.name}
              onChange={(v) => patch(lang, { name: v ?? "" })}
              required={lang === "en"}
            />
            <TextField
              label={`Name plural ${suffix}`}
              value={entry?.plural}
              onChange={(v) => patch(lang, { plural: v })}
            />
            <StringListField
              label={`Aliases ${suffix}`}
              value={entry?.aliases}
              onChange={(v) => patch(lang, { aliases: v })}
            />
            {showUnitLabels && (
              <TextField
                label={`Unit label ${suffix} — optional`}
                value={entry?.unit_label}
                onChange={(v) => patch(lang, { unit_label: v })}
                placeholder="egg"
              />
            )}
          </fieldset>
        );
      })}
      <div className="flex items-end gap-2">
        <TextField
          label="Add a language (two-letter code)"
          value={newLanguage}
          onChange={(v) => setNewLanguage(v ?? "")}
          placeholder="de"
        />
        <button
          type="button"
          onClick={addLanguage}
          disabled={!canAdd}
          className="px-3 py-1.5 rounded border border-[var(--color-border)] text-sm hover:bg-[var(--color-surface-2)] disabled:opacity-50"
        >
          Add
        </button>
      </div>
    </section>
  );
}
