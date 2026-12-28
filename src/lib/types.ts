// Mirrors src-tauri/src/model.rs serde structs.
// Field shapes follow pocket-nutrition-knowledge/schemas/*.schema.json.

export type FoodGroup =
  | "meat"
  | "fish"
  | "shellfish"
  | "vegetable"
  | "cereal"
  | "dairy"
  | "beverage"
  | "egg"
  | "fat"
  | "fruit"
  | "legume"
  | "nut_seed"
  | "spice_herb"
  | "sweetener"
  | "baked_good"
  | "sauce"
  | "processed_meat"
  | "prepared_dish"
  | "seaweed"
  | "alcohol"
  | "other";

export type StateKey = "raw" | "cooked" | "processed";

export interface StateMetadata {
  portion_g?: number | null;
  density_g_ml?: number | null;
}

export type TypicalState =
  | StateKey
  | "boiled"
  | "steamed"
  | "grilled"
  | "roasted"
  | "fried";

export type CookingMethod =
  | "boiled"
  | "steamed"
  | "grilled"
  | "roasted"
  | "fried"
  | "cooked";

export type SourceMappingCookingMethod = CookingMethod | "raw" | "dry";

export type Source =
  | "ciqual"
  | "mccance"
  | "usda"
  | "usda_foundation"
  | "usda_sr"
  | "bls"
  | "nevo"
  | "matvaretabellen"
  | "livsmedelsverket"
  | "frida"
  | "fineli"
  | "isgem"
  | "crea"
  | "reference";

export type ServingMode = "item" | "weight" | "volume" | "measure";

/** What a food is called in one language. */
export interface FoodNames {
  name: string;
  plural?: string;
  aliases?: string[];
  /** Name of one unit when serving_mode is "item". */
  unit_label?: string;
}

export interface Ingredient {
  id: string;
  /** Two-letter language code → names. "en" is required. */
  names: Record<string, FoodNames>;
  // serving_mode = "item" → eaten by countable unit (egg, yogurt); the
  // unit_label of each language names the unit. Absent defaults to weight downstream.
  serving_mode?: ServingMode;
  food_group: FoodGroup;
  states: Record<StateKey, StateMetadata>;
  notes?: string;
  can_eat_raw?: boolean;
  can_eat_cooked?: boolean;
  typical_state?: TypicalState;
  serving_unit_types?: string[];
  display_unit?: "g" | "ml";
  absorption_factors?: Record<string, number>;
  foodex2?: string;
  /** Base ingredient whose cooking yields this one inherits. */
  variant_of?: string;
  /** Same food as this parent: it takes every value it does not store. */
  extends?: string;
  made_from?: { ingredient: string; process: string };
  part_of?: string;
  /** Why no food table describes this food. */
  unavailable?: string;
}

export interface SourceMapping {
  source: Source;
  source_id: string;
  canonical_ingredient_id?: string | null;
  label?: string;
  cooking_method?: SourceMappingCookingMethod;
  match_method?: string;
  confidence?: number;
  meta?: Record<string, string>;
  notes?: string;
  /** Why the training pipeline does not read this row. */
  ignored?: string;
  /** Verdict of the reader who compared the row with the ingredient. */
  review?: { ingredient: string; verdict: string; reader: string; reason: string; rechecked_by?: string };
}

export interface CookingRelationship {
  raw_id: string;
  cooking_method: CookingMethod;
  /** Absent when nobody measured it: the file only holds retentions. */
  yield_factor?: number;
  confidence?: number;
  source?: string;
  notes?: string;
  nutrient_retention?: Record<string, number>;
}

export interface CompletenessScore {
  overall: number;
  identity: number;
  sources: number;
  cooking: number;
  mapping_count: number;
  linked_mapping_count: number;
  validated_mapping_count: number;
  relationship_count: number;
  needs_cooking: boolean;
}

export interface IngredientSummary {
  id: string;
  name_en: string;
  name_fr?: string;
  food_group: FoodGroup;
  states: string[];
  display_unit?: "g" | "ml";
  completeness: CompletenessScore;
}

export interface IngredientsListResponse {
  items: IngredientSummary[];
  total: number;
  facets: { food_group: Record<string, number> };
}

export type IngredientSortKey =
  | "name"
  | "score_asc"
  | "score_desc"
  | "unvalidated_desc"
  | "unvalidated_asc";

export interface IngredientsListFilter {
  search?: string;
  food_group?: FoodGroup;
  offset?: number;
  limit?: number;
  orphans_filter?: "hide" | "only" | "all";
  sort?: IngredientSortKey;
}

export interface SourceStats {
  total: number;
  linked: number;
  composite: number;
  unlinked: number;
}

export interface DashboardStats {
  total_ingredients: number;
  by_food_group: Record<string, number>;
  total_mappings: number;
  mappings_by_source: Record<string, SourceStats>;
  total_relationships: number;
}

export interface IngredientDetailResponse {
  ingredient: Ingredient;
  mappings: SourceMapping[];
  relationships: CookingRelationship[];
}

export interface UnlinkedMapping extends SourceMapping {
  // Convenience flat fields surfaced by backend
}
