# K-12 Schools 2019

WorldWideView Rust data-source package for `arcgis.d82d93dffc93.l0`.

ArcGIS FeatureServer layer 'Schools_2019' from 'K-12 Schools 2019'. K-12 public and private schools in the six-county SACOG region, for planning purposes only

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d82d93dffc9341aa822b66ac357f5092
- Service: https://services6.arcgis.com/YBp5dUuxCMd8W1EI/arcgis/rest/services/Schools_2019/FeatureServer
- Layer: `Schools_2019` (`esriGeometryPoint`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
