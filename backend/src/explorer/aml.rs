//! On-demand PublicAML assessments. No cache, automatic retries or background requests.
use super::Explorer;
use crate::{
    bitcoin as protocol,
    providers::{Error, now},
};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct AmlReport {
    pub address: String,
    pub network: &'static str,
    pub source: &'static str,
    pub updated_at: u64,
    pub found: bool,
    pub score: Option<f64>,
    pub level: Option<String>,
    pub label: Option<String>,
    pub direct_exposure: Option<f64>,
    pub indirect_exposure: Option<f64>,
    pub attributions: Vec<Attribution>,
    pub source_of_funds_risk: Option<String>,
    pub source_of_funds_complete: Option<bool>,
    pub fund_sources: Vec<FundSource>,
    pub risk_sources: Vec<RiskSource>,
    pub counterparties: Vec<Counterparty>,
}
#[derive(Serialize)]
pub struct Attribution {
    pub axis: String,
    pub category: String,
}
#[derive(Serialize)]
pub struct FundSource {
    pub label: Option<String>,
    pub category: Option<String>,
    pub percentage: f64,
}
#[derive(Serialize)]
pub struct RiskSource {
    pub category: Option<String>,
    pub source: Option<String>,
    pub score: f64,
    pub hops: u64,
}
#[derive(Serialize)]
pub struct Counterparty {
    pub id: String,
    pub label: Option<String>,
    pub category: Option<String>,
    pub transactions: u64,
}

fn text(value: &Value) -> Result<Option<String>, Error> {
    if value.is_null() {
        return Ok(None);
    }
    let text = value
        .as_str()
        .filter(|text| text.len() <= 160 && !text.chars().any(char::is_control))
        .ok_or(Error::InvalidResponse)?;
    Ok((!text.is_empty()).then(|| text.to_owned()))
}
fn score(value: &Value) -> Result<Option<f64>, Error> {
    if value.is_null() {
        return Ok(None);
    }
    value
        .as_f64()
        .filter(|score| score.is_finite() && (0.0..=100.0).contains(score))
        .map(Some)
        .ok_or(Error::InvalidResponse)
}
fn items(value: &Value) -> Result<&[Value], Error> {
    if value.is_null() {
        return Ok(&[]);
    }
    value
        .as_array()
        .filter(|items| items.len() <= 100)
        .map(Vec::as_slice)
        .ok_or(Error::InvalidResponse)
}
fn report(value: Value, address: &str) -> Result<AmlReport, Error> {
    let entities = value["entities"]
        .as_array()
        .filter(|items| items.len() <= 1)
        .ok_or(Error::InvalidResponse)?;
    let mut result = AmlReport {
        address: address.into(),
        network: "mainnet",
        source: "publicaml",
        updated_at: now(),
        found: false,
        score: None,
        level: None,
        label: None,
        direct_exposure: None,
        indirect_exposure: None,
        attributions: vec![],
        source_of_funds_risk: None,
        source_of_funds_complete: None,
        fund_sources: vec![],
        risk_sources: vec![],
        counterparties: vec![],
    };
    let Some(entity) = entities.first() else {
        if !items(&value["not_found"])?.iter().any(|item| {
            item["wallet_address"].as_str() == Some(address)
                && item["chain"].as_str() == Some("BTC")
        }) {
            return Err(Error::InvalidResponse);
        }
        return Ok(result);
    };
    if entity["wallet_address"].as_str() != Some(address) || entity["chain"].as_str() != Some("BTC")
    {
        return Err(Error::InvalidResponse);
    }
    result.found = true;
    result.label = text(&entity["label"])?;
    let risk = &entity["risk"];
    if !risk["scored"].is_null() && !risk["scored"].is_boolean() {
        return Err(Error::InvalidResponse);
    }
    if risk["scored"].as_bool() != Some(false) {
        result.score = score(&risk["score"])?;
        result.level = text(&risk["level"])?;
        if result.score.is_some()
            && !matches!(
                result.level.as_deref(),
                Some("LOW" | "MEDIUM" | "HIGH" | "CRITICAL")
            )
        {
            return Err(Error::InvalidResponse);
        }
        if result.score.is_none() {
            result.level = None;
        }
    }
    result.direct_exposure = score(&risk["breakdown"]["direct_exposure"])?;
    result.indirect_exposure = score(&risk["breakdown"]["indirect_exposure"])?;
    for axis in [
        "business",
        "actor",
        "legal_status",
        "asset_control",
        "membership",
        "account_type",
        "structure",
    ] {
        if let Some(category) = text(&entity["axes"][axis]["category"])? {
            result.attributions.push(Attribution {
                axis: axis.into(),
                category,
            });
        }
    }
    let funds = &entity["source_of_funds"];
    result.source_of_funds_risk = text(&funds["risk_summary"])?;
    result.source_of_funds_complete = if funds["coverage"]["complete"].is_null() {
        None
    } else {
        Some(
            funds["coverage"]["complete"]
                .as_bool()
                .ok_or(Error::InvalidResponse)?,
        )
    };
    for source in items(&funds["top_sources"])?.iter().take(5) {
        result.fund_sources.push(FundSource {
            label: text(&source["label"])?,
            category: text(&source["category"])?,
            percentage: score(&source["percentage"])?.ok_or(Error::InvalidResponse)?,
        });
    }
    for source in items(&risk["breakdown"]["propagated_sources"])?
        .iter()
        .take(10)
    {
        result.risk_sources.push(RiskSource {
            category: text(&source["category"])?,
            source: text(&source["source"])?,
            score: score(&source["score"])?.ok_or(Error::InvalidResponse)?,
            hops: source["hops"]
                .as_u64()
                .filter(|hops| *hops <= 100)
                .ok_or(Error::InvalidResponse)?,
        });
    }
    for party in items(&entity["counterparties"])?.iter().take(5) {
        let id = party["address"]
            .as_str()
            .filter(|id| protocol::address(id).is_some() || protocol::hash(id).is_some())
            .ok_or(Error::InvalidResponse)?;
        result.counterparties.push(Counterparty {
            id: id.into(),
            label: text(&party["label"])?,
            category: text(&party["category"])?,
            transactions: party["tx_count"]
                .as_u64()
                .filter(|count| *count <= 9_007_199_254_740_991)
                .ok_or(Error::InvalidResponse)?,
        });
    }
    Ok(result)
}
impl Explorer {
    pub async fn address_aml(&self, id: &str) -> Result<AmlReport, Error> {
        let address = protocol::address(id)
            .ok_or(Error::InvalidInput)?
            .to_string();
        report(self.providers.public_aml(&address).await?, &address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const ADDRESS: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
    fn fixture() -> Value {
        json!({"entities":[{"wallet_address":ADDRESS,"chain":"BTC","label":"Known entity","risk":{"score":80.0,"level":"HIGH","scored":true,"breakdown":{"direct_exposure":0,"indirect_exposure":80,"propagated_sources":[{"category":"coinjoin","source":"publicaml:structural","score":80,"hops":3}]}},"axes":{"actor":{"category":"individual"}},"source_of_funds":{"risk_summary":"low","coverage":{"complete":false},"top_sources":[{"label":"Known source","category":"misc","percentage":70.2}]},"counterparties":[{"address":ADDRESS,"label":null,"category":null,"tx_count":5}]}],"not_found":[]})
    }
    #[test]
    fn reports_validate_scores_network_identity_and_bound_optional_stats() {
        let result = report(fixture(), ADDRESS).unwrap();
        assert_eq!(result.score, Some(80.0));
        assert_eq!(result.level.as_deref(), Some("HIGH"));
        assert_eq!(result.source_of_funds_complete, Some(false));
        assert_eq!(result.counterparties.len(), 1);
        for case in 0..6 {
            let mut value = fixture();
            match case {
                0 => value["entities"][0]["chain"] = json!("ETH"),
                1 => value["entities"][0]["wallet_address"] = json!("different"),
                2 => value["entities"][0]["risk"]["score"] = json!(101),
                3 => value["entities"][0]["risk"]["level"] = json!("CLEAN"),
                4 => {
                    value["entities"][0]["counterparties"][0]["address"] =
                        json!("javascript:alert(1)")
                }
                _ => value["entities"][0]["label"] = json!("x".repeat(161)),
            }
            assert!(report(value, ADDRESS).is_err());
        }
    }
    #[test]
    fn missing_or_unscored_addresses_are_never_reported_as_zero_risk() {
        let value = json!({"entities":[],"not_found":[{"wallet_address":ADDRESS,"chain":"BTC","reason":"not_indexed"}]});
        let result = report(value, ADDRESS).unwrap();
        assert!(!result.found);
        assert!(result.score.is_none());
        let mut value = fixture();
        value["entities"][0]["risk"]["scored"] = json!(false);
        value["entities"][0]["risk"]["score"] = json!(0);
        let result = report(value, ADDRESS).unwrap();
        assert!(result.found);
        assert!(result.score.is_none());
        assert!(result.level.is_none());
        let mut value = fixture();
        value["entities"][0]["risk"]["score"] = json!(0);
        value["entities"][0]["risk"]["level"] = json!("LOW");
        assert_eq!(report(value, ADDRESS).unwrap().score, Some(0.0));
        assert!(report(json!({"entities":[],"not_found":[]}), ADDRESS).is_err());
    }
}
