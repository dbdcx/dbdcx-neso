# neso

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The half-hourly generation mix and carbon intensity of electricity in Great Britain since 2009, from the National Energy System Operator.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`neso_generation_mix`](#neso_generation_mix) | GB generation mix and carbon intensity (NESO) |

An argument that is left out or NULL has its default. Some names are words of SQL and need quotes, e.g. `"limit" => …`.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://api.neso.energy`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### neso_generation_mix

`neso_generation_mix(limit => …, offset => …)`: GB generation mix and carbon intensity (NESO).

```sql
SELECT * FROM neso_generation_mix("limit" => 48) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `limit` | bigint | 17520 | half-hours to read, newest first (17520 is a year); at least 1; at most 40000 |
| `offset` | bigint |  | half-hours to skip, to read older ones; at least 0 |

| Column | Type | |
| --- | --- | --- |
| `DATETIME` | varchar | Start of the half-hour, UTC. |
| `GAS` | double | Generation from gas, MW. |
| `COAL` | double | Generation from coal, MW. |
| `NUCLEAR` | double | Generation from nuclear, MW. |
| `WIND` | double | Generation from transmission-connected wind, MW. |
| `WIND_EMB` | double | Generation from embedded wind (connected to distribution networks), MW. |
| `HYDRO` | double | Generation from hydro, MW. |
| `IMPORTS` | double | Generation from interconnector imports, MW. |
| `BIOMASS` | double | Generation from biomass, MW. |
| `OTHER` | double | Generation from other fuels, MW. |
| `SOLAR` | double | Generation from solar, MW. |
| `STORAGE` | double | Generation from storage, MW. |
| `GENERATION` | double | Generation from all sources, imports and storage included, MW. |
| `CARBON_INTENSITY` | double | Carbon dioxide emitted per kilowatt hour of electricity consumed, gCO2/kWh. |
| `LOW_CARBON` | double | Generation from low-carbon sources (wind, solar, hydro, nuclear, biomass), MW. |
| `ZERO_CARBON` | double | Generation from zero-carbon sources (wind, solar, hydro, nuclear), MW. |
| `RENEWABLE` | double | Generation from renewable sources (wind, hydro, solar), MW. |
| `FOSSIL` | double | Generation from fossil fuels (coal, gas), MW. |
| `GAS_perc` | double | Share of generation from gas, %. |
| `COAL_perc` | double | Share of generation from coal, %. |
| `NUCLEAR_perc` | double | Share of generation from nuclear, %. |
| `WIND_perc` | double | Share of generation from transmission-connected wind, %. |
| `WIND_EMB_perc` | double | Share of generation from embedded wind (connected to distribution networks), %. |
| `HYDRO_perc` | double | Share of generation from hydro, %. |
| `IMPORTS_perc` | double | Share of generation from interconnector imports, %. |
| `BIOMASS_perc` | double | Share of generation from biomass, %. |
| `OTHER_perc` | double | Share of generation from other fuels, %. |
| `SOLAR_perc` | double | Share of generation from solar, %. |
| `STORAGE_perc` | double | Share of generation from storage, %. |
| `LOW_CARBON_perc` | double | Share of generation from low-carbon sources (wind, solar, hydro, nuclear, biomass), %. |
| `ZERO_CARBON_perc` | double | Share of generation from zero-carbon sources (wind, solar, hydro, nuclear), %. |
| `RENEWABLE_perc` | double | Share of generation from renewable sources (wind, hydro, solar), %. |
| `FOSSIL_perc` | double | Share of generation from fossil fuels (coal, gas), %. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request returns all records.
Records are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:neso` builds `bazel-bin/neso.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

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
| [neso](https://www.neso.energy/data-portal/historic-generation-mix) | NESO Open Data Licence | Supported by National Energy SO Open Data |
