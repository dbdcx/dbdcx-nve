# nve

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The weekly filling of the hydropower reservoirs of Norway since 1995, from the Norwegian Water Resources and Energy Directorate.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`nve_reservoirs`](#nve_reservoirs) | Norway hydro reservoir filling by week |
| [`nve_reservoir_ranges`](#nve_reservoir_ranges) | Norway hydro reservoir filling: minimum, median and maximum by week |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://biapi.nve.no`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### nve_reservoirs

`nve_reservoirs()`: Norway hydro reservoir filling by week.

```sql
SELECT * FROM nve_reservoirs() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `dato_Id` | varchar | Date of the measurement: the Sunday that ends the week. |
| `omrType` | varchar | Kind of area: NO (all of Norway), EL (electricity price area) or VASS (watercourse area). |
| `omrnr` | bigint | Number of the area within its kind, e.g. EL 2 is price area NO2; 0 for all of Norway. |
| `iso_aar` | bigint | ISO year. |
| `iso_uke` | bigint | ISO week. |
| `fyllingsgrad` | double | Filling as a fraction of capacity, 0 to 1. |
| `kapasitet_TWh` | double | Reservoir capacity, TWh. |
| `fylling_TWh` | double | Energy stored, TWh. |
| `fyllingsgrad_forrige_uke` | double | Filling the week before, as a fraction of capacity. |
| `endring_fyllingsgrad` | double | Change in filling since the week before, as a fraction of capacity. |
| `neste_Publiseringsdato` | varchar | When the next week's figures are published. |

### nve_reservoir_ranges

`nve_reservoir_ranges()`: Norway hydro reservoir filling: minimum, median and maximum by week.

```sql
SELECT * FROM nve_reservoir_ranges() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `omrType` | varchar | Kind of area: NO (all of Norway), EL (electricity price area) or VASS (watercourse area). |
| `omrnr` | bigint | Number of the area within its kind, e.g. EL 2 is price area NO2; 0 for all of Norway. |
| `iso_uke` | bigint | ISO week. |
| `minFyllingsgrad` | double | Lowest filling for the week, as a fraction of capacity. |
| `minFyllingTWH` | double | Lowest energy stored for the week, TWh. |
| `medianFyllingsGrad` | double | Median filling for the week, as a fraction of capacity. |
| `medianFylling_TWH` | double | Median energy stored for the week, TWh. |
| `maxFyllingsgrad` | double | Highest filling for the week, as a fraction of capacity. |
| `maxFyllingTWH` | double | Highest energy stored for the week, TWh. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request returns all records.
Records are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:nve` builds `bazel-bin/nve.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [nve](https://www.nve.no/energi/analyser-og-statistikk/magasinstatistikk/) | Norwegian Licence for Open Government Data (NLOD) 2.0 | Norwegian Water Resources and Energy Directorate (NVE) |
