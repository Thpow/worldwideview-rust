# Seattle Police Department Beats: Beats

WorldWideView Rust data-source package for `arcgis.dff2471faed9.l0`.

ArcGIS FeatureServer layer 'Beats' from 'Seattle Police Department Beats'. Seattle Police Department administrative beats, 2019-present.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dff2471faed94c0a84316121297b0d20
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/SPD_Beats_2019/FeatureServer
- Layer: `Beats` (`esriGeometryPolygon`)
- Owner: `SPDGIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
