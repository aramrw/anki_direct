#![allow(non_snake_case)]

use indexmap::IndexMap;
use num_traits::PrimInt;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    anki::AnkiQuery,
    error::AnkiResult,
    generic::GenericRequestBuilder,
    result::FieldData,
    CardsProxy, Number,
};

/// Scheduling and note-field details for a single Anki card returned by `cardsInfo`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CardInfo {
    pub cardId: i64,
    pub note: i64,
    pub deckName: String,
    pub modelName: String,
    /// Card type: `0` = new, `1` = learning, `2` = review, `3` = relearning.
    #[serde(rename = "type")]
    pub card_type: i32,
    /// Queue state: `-1` = suspended, `0` = new, `1` = learning, `2` = review, `3` = day learning.
    pub queue: i32,
    /// Current interval in days (negative values represent seconds in learning).
    pub interval: i32,
    pub reps: i32,
    pub lapses: i32,
    #[serde(default)]
    pub factor: i32,
    pub fields: IndexMap<String, FieldData>,
}

impl CardsProxy {
    /// Finds card IDs in Anki matching `query` via `findCards`.
    pub fn find_cards(&self, query: AnkiQuery) -> AnkiResult<Vec<i64>> {
        let params = json!({
            "query": query.to_string(),
        });
        let payload = GenericRequestBuilder::default()
            .action("findCards".into())
            .version(self.version)
            .params(Some(params))
            .build()
            .unwrap();
        self.post_generic_request::<Vec<i64>>(payload)
    }

    /// Retrieves detailed scheduling and field info for the given card IDs via `cardsInfo`.
    pub fn cards_info(&self, ids: &[impl PrimInt]) -> AnkiResult<Vec<CardInfo>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let params = json!({
            "cards": Number::from_slice_to_vec(ids),
        });
        let payload = GenericRequestBuilder::default()
            .action("cardsInfo".into())
            .version(self.version)
            .params(Some(params))
            .build()
            .unwrap();
        self.post_generic_request::<Vec<CardInfo>>(payload)
    }
}

#[cfg(test)]
mod card_tests {
    use super::*;

    #[test]
    fn test_deserialize_card_info() {
        let json = r#"{
            "cardId": 1795027957575,
            "note": 1795027957574,
            "deckName": "deutch",
            "modelName": "aramrw",
            "type": 2,
            "queue": 2,
            "interval": 2,
            "reps": 14,
            "lapses": 3,
            "factor": 1900,
            "fields": {
                "wordDictionaryForm": {"value": "heißen", "order": 0}
            }
        }"#;
        let info: CardInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.cardId, 1795027957575);
        assert_eq!(info.card_type, 2);
        assert_eq!(info.queue, 2);
        assert_eq!(info.interval, 2);
        assert_eq!(info.lapses, 3);
        assert_eq!(info.fields["wordDictionaryForm"].value, "heißen");
    }
}
