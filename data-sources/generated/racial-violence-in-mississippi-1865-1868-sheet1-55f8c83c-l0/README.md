# Sheet1 (bdeoliv1 ucirvine)

WorldWideView Rust data-source package for `arcgis.55f8c83ce790.l0`.

ArcGIS FeatureServer layer 'Sheet1' from 'Racial Violence in Mississippi 1865-1868'. This map displays incidents of racial violence across Mississippi between 1865 and 1868, capturing the instability that defined the early Reconstruction period. Drawing from contemporary newspaper accounts, it documents killings, assaults, and mob attacks against Black individuals across both rural counties and emerging urban centres. Rather than p

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55f8c83ce7904ec28432a14d4a127a6d
- Service: https://services2.arcgis.com/zzN1kKcv4jyJtkCg/arcgis/rest/services/Racial_Violence_in_Mississippi_1865-1868/FeatureServer
- Layer: `Sheet1` (`esriGeometryPoint`)
- Owner: `bdeoliv1_ucirvine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
