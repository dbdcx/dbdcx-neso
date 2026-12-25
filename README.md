<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>NESO: British Generation Mix</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The half-hourly generation mix and carbon intensity of
electricity in Great Britain since 2009, from the National Energy System Operator. [More](docs/neso.md).

```sql
SELECT * FROM neso_generation_mix("limit" => 48) LIMIT 10
```

```sh
bazel build //:neso   # bazel-bin/neso.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
