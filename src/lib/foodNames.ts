import type { FoodNames } from "./types";

export type Names = Record<string, FoodNames>;

const LANGUAGE_CODE = /^[a-z]{2}$/;

export const isLanguageCode = (code: string): boolean => LANGUAGE_CODE.test(code);

const isEmpty = (entry: FoodNames): boolean =>
  !entry.name && !entry.plural && !entry.unit_label && !entry.aliases?.length;

/** The names to save: a language whose fields were all cleared is left out. */
export const withoutEmptyLanguages = (names: Names): Names =>
  Object.fromEntries(Object.entries(names).filter(([, entry]) => !isEmpty(entry)));

export const withoutUnitLabels = (names: Names): Names =>
  Object.fromEntries(
    Object.entries(names).map(([lang, entry]) => [lang, { ...entry, unit_label: undefined }]),
  );
