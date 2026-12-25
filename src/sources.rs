//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::Source;
use crate::value::{Column, Type};

/// GB generation mix and carbon intensity (NESO)
pub struct GenerationMix;

impl Source for GenerationMix {
    const COLUMNS: &'static [Column] = &[
        ("DATETIME", Type::Varchar),
        ("GAS", Type::Double),
        ("COAL", Type::Double),
        ("NUCLEAR", Type::Double),
        ("WIND", Type::Double),
        ("WIND_EMB", Type::Double),
        ("HYDRO", Type::Double),
        ("IMPORTS", Type::Double),
        ("BIOMASS", Type::Double),
        ("OTHER", Type::Double),
        ("SOLAR", Type::Double),
        ("STORAGE", Type::Double),
        ("GENERATION", Type::Double),
        ("CARBON_INTENSITY", Type::Double),
        ("LOW_CARBON", Type::Double),
        ("ZERO_CARBON", Type::Double),
        ("RENEWABLE", Type::Double),
        ("FOSSIL", Type::Double),
        ("GAS_perc", Type::Double),
        ("COAL_perc", Type::Double),
        ("NUCLEAR_perc", Type::Double),
        ("WIND_perc", Type::Double),
        ("WIND_EMB_perc", Type::Double),
        ("HYDRO_perc", Type::Double),
        ("IMPORTS_perc", Type::Double),
        ("BIOMASS_perc", Type::Double),
        ("OTHER_perc", Type::Double),
        ("SOLAR_perc", Type::Double),
        ("STORAGE_perc", Type::Double),
        ("LOW_CARBON_perc", Type::Double),
        ("ZERO_CARBON_perc", Type::Double),
        ("RENEWABLE_perc", Type::Double),
        ("FOSSIL_perc", Type::Double),
    ];
    const RECORDS: &'static [&'static str] = &["result", "records"];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(Url::new("https://api.neso.energy/api/3/action/datastore_search")
            .with("resource_id", "f93d1835-75bc-43e5-84ad-12472b180a98")
            .with("sort", "DATETIME desc")
            .with(
                "limit",
                in_range("limit", call.optional_integer_argument(0)?.unwrap_or(17_520), 1, 40_000)?,
            )
            .with_optional(
                "offset",
                call.optional_integer_argument(1)?
                    .map(|value| in_range("offset", value, 0, i64::MAX))
                    .transpose()?,
            ))
    }
}

fn in_range(name: &str, value: i64, minimum: i64, maximum: i64) -> Result<i64, Error> {
    if !(minimum..=maximum).contains(&value) {
        return Err(Error::new(format!(
            "{name} must be from {minimum} to {maximum}, not {value}"
        )));
    }
    Ok(value)
}
