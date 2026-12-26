//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::Source;
use crate::value::{Column, Type};

/// Norway hydro reservoir filling by week
pub struct Reservoirs;

impl Source for Reservoirs {
    const COLUMNS: &'static [Column] = &[
        ("dato_Id", Type::Date),
        ("omrType", Type::Varchar),
        ("omrnr", Type::BigInt),
        ("iso_aar", Type::BigInt),
        ("iso_uke", Type::BigInt),
        ("fyllingsgrad", Type::Double),
        ("kapasitet_TWh", Type::Double),
        ("fylling_TWh", Type::Double),
        ("fyllingsgrad_forrige_uke", Type::Double),
        ("endring_fyllingsgrad", Type::Double),
        ("neste_Publiseringsdato", Type::LocalTimestamp),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(Url::new(
            "https://biapi.nve.no/magasinstatistikk/api/Magasinstatistikk/HentOffentligData",
        ))
    }
}

/// Norway hydro reservoir filling: minimum, median and maximum by week
pub struct ReservoirRanges;

impl Source for ReservoirRanges {
    const COLUMNS: &'static [Column] = &[
        ("omrType", Type::Varchar),
        ("omrnr", Type::BigInt),
        ("iso_uke", Type::BigInt),
        ("minFyllingsgrad", Type::Double),
        ("minFyllingTWH", Type::Double),
        ("medianFyllingsGrad", Type::Double),
        ("medianFylling_TWH", Type::Double),
        ("maxFyllingsgrad", Type::Double),
        ("maxFyllingTWH", Type::Double),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(Url::new(
            "https://biapi.nve.no/magasinstatistikk/api/Magasinstatistikk/HentOffentligDataMinMaxMedian",
        ))
    }
}
