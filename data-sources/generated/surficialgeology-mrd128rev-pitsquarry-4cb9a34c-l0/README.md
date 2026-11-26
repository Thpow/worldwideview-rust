# Surficial Geology (MRD128REV) — PitsQuarry

WorldWideView Rust data-source package for `arcgis.4cb9a34cacc0.l0`.

ArcGIS FeatureServer layer 'PitsQuarry' from 'SurficialGeology (MRD128REV)'. Surficial Geology contains layers which depict the distribution and characteristics of surficial deposits across southern Ontario. Data include surficial geology units, linear features such as eskers and bluffs, point features such as drumlins or striae, gravel pit and quarry locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4cb9a34cacc04633bb85c708239877e0
- Service: https://services2.arcgis.com/zVN3OC2fz0Sgv7ip/arcgis/rest/services/SurficialGeologyMRD128REV/FeatureServer
- Layer: `PitsQuarry` (`esriGeometryPoint`)
- Owner: `dodgejo2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
