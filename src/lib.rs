//! NVE: Norwegian Hydropower Reservoirs. sources.rs has what the functions ask for and their columns, and json.rs their
//! implementation.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod http;
mod json;
mod sources;
mod value;

use json::Read;

dbdcx::export! {
    table "nve_reservoirs" => Read<sources::Reservoirs>,
    table "nve_reservoir_ranges" => Read<sources::ReservoirRanges>,
}
