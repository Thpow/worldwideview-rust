# Lightning Delay

WorldWideView Rust data-source package for `arcgis.63dcdfe57518.l0`.

ArcGIS FeatureServer layer 'lightningdelay' from 'LightningDelay'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63dcdfe57518478a805d81a64b2b0178
- Service: https://services5.arcgis.com/VkerMMzwuE36WJsD/arcgis/rest/services/lightningdelay/FeatureServer
- Layer: `lightningdelay` (`esriGeometryPoint`)
- Owner: `powelas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
