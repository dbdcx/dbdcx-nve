<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>NVE: Norwegian Hydropower Reservoirs</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The weekly filling of the hydropower reservoirs of
Norway since 1995, from the Norwegian Water Resources and Energy Directorate. [More](docs/nve.md).

```sql
SELECT * FROM nve_reservoirs() LIMIT 10
```

```sh
bazel build //:nve   # bazel-bin/nve.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
