//! Domain structs mirroring pocket-nutrition/knowledge YAML schemas.
//!
//! Schema authority lives in pocket-nutrition/knowledge/schemas/*.schema.json. These
//! Rust structs are the on-the-wire shape used by Tauri commands and by the
//! YAML round-trip; jsonschema is the validation layer enforced at write time.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FoodGroup {
    Meat,
    Fish,
    Shellfish,
    Vegetable,
    Cereal,
    Dairy,
    Beverage,
    Egg,
    Fat,
    Fruit,
    Legume,
    NutSeed,
    SpiceHerb,
    Sweetener,
    BakedGood,
    Sauce,
    ProcessedMeat,
    PreparedDish,
    Seaweed,
    Alcohol,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TypicalState {
    Raw,
    Cooked,
    Processed,
    Boiled,
    Steamed,
    Grilled,
    Roasted,
    Fried,
}

/// Natural measurement mode for an ingredient. `Item` = countable whole units
/// (egg, yogurt), which carry a `unit_label_en` / `unit_label_fr`. Absent
/// defaults to weight downstream.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ServingMode {
    Item,
    Weight,
    Volume,
    Measure,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CookingMethod {
    Boiled,
    Steamed,
    Grilled,
    Roasted,
    Fried,
    Cooked,
}

impl CookingMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            CookingMethod::Boiled => "boiled",
            CookingMethod::Steamed => "steamed",
            CookingMethod::Grilled => "grilled",
            CookingMethod::Roasted => "roasted",
            CookingMethod::Fried => "fried",
            CookingMethod::Cooked => "cooked",
        }
    }
}

/// Cooking method on a SourceMapping is wider: it may also be "raw".
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum SourceMappingCookingMethod {
    Raw,
    Boiled,
    Steamed,
    Grilled,
    Roasted,
    Fried,
    Cooked,
    // Serializes to "dry" — must match the source_mapping schema enum and the
    // frontend SourceMappingCookingMethod type (both use "dry", not "dried").
    Dry,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Ciqual,
    Mccance,
    Usda,
    UsdaFoundation,
    UsdaSr,
    Bls,
    // National tables read from the EFSA EU Food Composition Database snapshot.
    Nevo,
    Matvaretabellen,
    Livsmedelsverket,
    Frida,
    Fineli,
    Isgem,
    Crea,
    Reference,
}

impl Source {
    pub fn as_dir(self) -> &'static str {
        match self {
            Source::Ciqual => "ciqual",
            Source::Mccance => "mccance",
            Source::Usda => "usda",
            Source::UsdaFoundation => "usda_foundation",
            Source::UsdaSr => "usda_sr",
            Source::Bls => "bls",
            Source::Nevo => "nevo",
            Source::Matvaretabellen => "matvaretabellen",
            Source::Livsmedelsverket => "livsmedelsverket",
            Source::Frida => "frida",
            Source::Fineli => "fineli",
            Source::Isgem => "isgem",
            Source::Crea => "crea",
            Source::Reference => "reference",
        }
    }

    pub fn all() -> &'static [Source] {
        &[
            Source::Ciqual,
            Source::Mccance,
            Source::Usda,
            Source::UsdaFoundation,
            Source::UsdaSr,
            Source::Bls,
            Source::Nevo,
            Source::Matvaretabellen,
            Source::Livsmedelsverket,
            Source::Frida,
            Source::Fineli,
            Source::Isgem,
            Source::Crea,
            Source::Reference,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StateMetadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portion_g: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density_g_ml: Option<f64>,
}

/// What a food is called in one language.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoodNames {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plural: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
    /// The name of one unit when `serving_mode` is `Item` (e.g. egg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_label: Option<String>,
}

/// The base food and the process that turns it into this one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeFrom {
    pub ingredient: String,
    pub process: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: String,
    /// Two-letter language code → names. The schema requires "en"; any other language is data.
    pub names: BTreeMap<String, FoodNames>,
    /// Natural measurement mode (item / weight / volume / measure).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serving_mode: Option<ServingMode>,
    pub food_group: FoodGroup,
    /// EFSA FoodEx2 base term, e.g. A003D for rice. Kept as written on save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foodex2: Option<String>,
    /// Base ingredient whose cooking yields this one inherits. Kept as written on save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_of: Option<String>,
    /// Same food in another shape or variety: it takes from this parent every value it does not store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    /// The food this one is made from; nothing is inherited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_from: Option<MadeFrom>,
    /// The food this one is a part of; nothing is inherited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<String>,
    /// Why no food table describes this food.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<String>,
    pub states: BTreeMap<String, StateMetadata>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_eat_raw: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_eat_cooked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typical_state: Option<TypicalState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serving_unit_types: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absorption_factors: Option<BTreeMap<String, f64>>,
}

impl Ingredient {
    pub fn name(&self, lang: &str) -> Option<&str> {
        self.names.get(lang).map(|n| n.name.as_str())
    }

    /// The English name, the one the editor lists and sorts by.
    pub fn name_en(&self) -> &str {
        self.name("en").unwrap_or(&self.id)
    }

    /// True when the id, or a name, plural or alias of any language, contains `query` (lower case).
    pub fn matches(&self, query: &str) -> bool {
        let labels = self.names.values().flat_map(|n| {
            std::iter::once(&n.name)
                .chain(n.plural.iter())
                .chain(n.aliases.iter().flatten())
        });
        std::iter::once(&self.id)
            .chain(labels)
            .any(|label| label.to_lowercase().contains(query))
    }
}

/// Verdict of the reader who compared the row with the ingredient.
/// It counts only for the ingredient it names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub ingredient: String,
    pub verdict: String,
    pub reader: String,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rechecked_by: Option<String>,
}

/// Who links a row: a person in the editor, or an AI through the MCP server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Human,
    Ai,
}

impl Actor {
    pub fn parse(name: &str) -> Self {
        if name == "human" {
            Actor::Human
        } else {
            Actor::Ai
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Actor::Human => "human",
            Actor::Ai => "ai",
        }
    }

    pub fn match_method(self) -> &'static str {
        match self {
            Actor::Human => "manual",
            Actor::Ai => "ai_review",
        }
    }

    pub fn confidence(self) -> f64 {
        match self {
            Actor::Human => 1.0,
            Actor::Ai => 0.9,
        }
    }

    /// A person settles the alarms the validation raises; an AI link still needs a second reader.
    fn second_reader(self) -> Option<String> {
        (self == Actor::Human).then(|| self.as_str().to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMapping {
    pub source: Source,
    pub source_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_ingredient_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooking_method: Option<SourceMappingCookingMethod>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Why the training pipeline does not read this row. Kept as written on save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ignored: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
}

impl SourceMapping {
    /// Verdicts that let a row stay linked.
    const ACCEPTED: [&'static str; 4] = ["same_food", "variety", "prepared_form", "added_fat"];

    /// Links the row and records the verdict the validation of the Knowledge repository asks for.
    pub fn link_to(&mut self, ingredient_id: &str, actor: Actor) -> Result<(), String> {
        if self.source == Source::Usda {
            return Err("an FNDDS row cannot be linked: its values are computed recipes".into());
        }
        self.review = Some(Review {
            ingredient: ingredient_id.to_string(),
            verdict: "same_food".into(),
            reader: actor.as_str().into(),
            reason: "Linked in the Knowledge Editor.".into(),
            rechecked_by: actor.second_reader(),
        });
        self.canonical_ingredient_id = Some(ingredient_id.to_string());
        self.match_method = Some(actor.match_method().into());
        self.confidence = Some(actor.confidence());
        Ok(())
    }

    /// A person confirms the link: a verdict already given for this ingredient is kept and countersigned.
    pub fn confirm_link(&mut self) -> Result<(), String> {
        let ingredient_id = match self.canonical_ingredient_id.clone() {
            Some(id) if self.is_linked() => id,
            _ => return Err("cannot validate an unlinked or composite mapping".into()),
        };
        let given = self.review.take().filter(|r| {
            r.ingredient == ingredient_id && Self::ACCEPTED.contains(&r.verdict.as_str())
        });
        self.link_to(&ingredient_id, Actor::Human)?;
        if let Some(review) = given {
            self.review = Some(Review {
                rechecked_by: Actor::Human.second_reader(),
                ..review
            });
        }
        Ok(())
    }

    /// Unlinks the row and keeps the refusal, so that no script links it again.
    pub fn unlink(&mut self, actor: Actor) {
        if let Some(ingredient) = self
            .canonical_ingredient_id
            .take()
            .filter(|id| id != Self::COMPOSITE_SENTINEL)
        {
            self.review = Some(Review {
                ingredient,
                verdict: "other_food".into(),
                reader: actor.as_str().into(),
                reason: "Unlinked in the Knowledge Editor.".into(),
                rechecked_by: actor.second_reader(),
            });
        }
    }

    /// "_composite" is the sentinel canonical_ingredient_id used to mark a
    /// source row as intentionally un-mappable to a single canonical
    /// ingredient (typically a multi-ingredient prepared dish).
    pub const COMPOSITE_SENTINEL: &'static str = "_composite";

    pub fn is_unlinked(&self) -> bool {
        self.canonical_ingredient_id.is_none()
            || self.canonical_ingredient_id.as_deref() == Some("")
    }

    pub fn is_composite(&self) -> bool {
        self.canonical_ingredient_id.as_deref() == Some(Self::COMPOSITE_SENTINEL)
    }

    pub fn is_linked(&self) -> bool {
        !self.is_unlinked() && !self.is_composite()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookingRelationship {
    pub raw_id: String,
    pub cooking_method: CookingMethod,
    /// Absent when nobody measured it: the file then only holds retentions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yield_factor: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutrient_retention: Option<BTreeMap<String, f64>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relationship_without_yield_factor_round_trips() {
        let yaml = "raw_id: apple\ncooking_method: boiled\nsource: bls_pair\nnutrient_retention:\n  vitamin_c_mg: 0.65\n";
        let rel: CookingRelationship = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(rel.yield_factor, None);
        assert_eq!(
            rel.nutrient_retention.as_ref().unwrap()["vitamin_c_mg"],
            0.65
        );
        assert!(!serde_yaml::to_string(&rel)
            .unwrap()
            .contains("yield_factor"));
    }

    #[test]
    fn relationship_with_yield_factor_keeps_it() {
        let rel: CookingRelationship =
            serde_yaml::from_str("raw_id: apple\ncooking_method: boiled\nyield_factor: 0.9\n")
                .unwrap();
        assert_eq!(rel.yield_factor, Some(0.9));
        assert!(serde_yaml::to_string(&rel)
            .unwrap()
            .contains("yield_factor: 0.9"));
    }

    #[test]
    fn source_mapping_unlinked_detection() {
        let m = SourceMapping {
            source: Source::Ciqual,
            source_id: "1".into(),
            canonical_ingredient_id: None,
            label: None,
            cooking_method: None,
            match_method: None,
            confidence: None,
            meta: None,
            notes: None,
            ignored: None,
            review: None,
        };
        assert!(m.is_unlinked());
        assert!(!m.is_composite());

        let m2 = SourceMapping {
            canonical_ingredient_id: Some("_composite".into()),
            ..m.clone()
        };
        assert!(!m2.is_unlinked());
        assert!(m2.is_composite());

        let m3 = SourceMapping {
            canonical_ingredient_id: Some("sweet_potato".into()),
            ..m
        };
        assert!(m3.is_linked());
    }

    fn mapping(yaml: &str) -> SourceMapping {
        serde_yaml::from_str(yaml).unwrap()
    }

    const REVIEWED: &str = "source: ciqual\nsource_id: '13089'\ncanonical_ingredient_id: banana\ncooking_method: dry\nignored: dried\nreview:\n  ingredient: banana\n  verdict: prepared_form\n  reader: light\n  reason: Dried banana\n";

    #[test]
    fn review_and_ignored_survive_a_load_and_save() {
        assert_eq!(serde_yaml::to_string(&mapping(REVIEWED)).unwrap(), REVIEWED);
    }

    #[test]
    fn linking_replaces_the_verdict_given_for_another_ingredient() {
        let mut m = mapping(REVIEWED);
        m.link_to("dried_banana", Actor::Human).unwrap();
        let review = m.review.unwrap();
        assert_eq!(review.ingredient, "dried_banana");
        assert_eq!(review.verdict, "same_food");
        assert_eq!(review.rechecked_by.as_deref(), Some("human"));
    }

    #[test]
    fn an_ai_link_still_needs_a_second_reader() {
        let mut m = mapping(REVIEWED);
        m.link_to("dried_banana", Actor::Ai).unwrap();
        assert_eq!(m.review.unwrap().rechecked_by, None);
        assert_eq!(m.confidence, Some(0.9));
    }

    #[test]
    fn confirming_a_link_keeps_its_verdict() {
        let mut m = mapping(REVIEWED);
        m.confirm_link().unwrap();
        let review = m.review.unwrap();
        assert_eq!(
            (review.verdict.as_str(), review.reader.as_str()),
            ("prepared_form", "light")
        );
        assert_eq!(review.rechecked_by.as_deref(), Some("human"));
    }

    #[test]
    fn unlinking_keeps_the_refusal() {
        let mut m = mapping(REVIEWED);
        m.unlink(Actor::Human);
        assert!(m.is_unlinked());
        assert_eq!(m.review.as_ref().unwrap().verdict, "other_food");
        assert!(m.confirm_link().is_err());
    }

    #[test]
    fn an_fndds_row_cannot_be_linked() {
        let mut m = mapping("source: usda\nsource_id: '1'\n");
        assert!(m.link_to("banana", Actor::Human).is_err());
        assert!(m.is_unlinked());
    }

    #[test]
    fn food_links_survive_a_load_and_save() {
        let yaml = "id: x\nnames:\n  en:\n    name: x\nfood_group: cereal\nextends: pasta\nmade_from:\n  ingredient: wheat\n  process: ground\npart_of: y\nunavailable: no table\nstates:\n  raw: {}\n";
        let ingredient: Ingredient = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(serde_yaml::to_string(&ingredient).unwrap(), yaml);
    }

    #[test]
    fn variant_of_survives_a_load_and_save() {
        let yaml = "id: rigatoni\nnames:\n  en:\n    name: rigatoni\nfood_group: cereal\nvariant_of: pasta\nstates:\n  raw:\n    portion_g: 80.0\n";
        let ingredient: Ingredient = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(ingredient.variant_of.as_deref(), Some("pasta"));
        let saved = serde_yaml::to_string(&ingredient).unwrap();
        assert!(
            saved.contains("food_group: cereal\nvariant_of: pasta\n"),
            "{saved}"
        );
    }

    const APPLE: &str = "id: apple\nnames:\n  de:\n    name: Apfel\n  en:\n    name: apple\n    plural: apples\n    aliases:\n    - eating apple\n    unit_label: apple\nfood_group: fruit\nstates:\n  raw: {}\n";

    #[test]
    fn names_of_every_language_survive_a_load_and_save() {
        let ingredient: Ingredient = serde_yaml::from_str(APPLE).unwrap();
        assert_eq!(ingredient.name_en(), "apple");
        assert_eq!(ingredient.name("de"), Some("Apfel"));
        assert_eq!(ingredient.name("fr"), None);
        assert_eq!(serde_yaml::to_string(&ingredient).unwrap(), APPLE);
    }

    #[test]
    fn a_food_matches_on_any_label_of_any_language() {
        let ingredient: Ingredient = serde_yaml::from_str(APPLE).unwrap();
        for query in ["apfel", "apples", "eating", "apple"] {
            assert!(ingredient.matches(query), "{query}");
        }
        assert!(!ingredient.matches("pear"));
    }

    #[test]
    fn foodex2_survives_a_load_and_save() {
        let yaml = "id: rice_white\nnames:\n  en:\n    name: white rice\nfood_group: cereal\nfoodex2: A003D\nstates:\n  raw:\n    portion_g: 75.0\n";
        let ingredient: Ingredient = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(ingredient.foodex2.as_deref(), Some("A003D"));
        let saved = serde_yaml::to_string(&ingredient).unwrap();
        assert!(
            saved.contains("food_group: cereal\nfoodex2: A003D\n"),
            "{saved}"
        );
    }
}
