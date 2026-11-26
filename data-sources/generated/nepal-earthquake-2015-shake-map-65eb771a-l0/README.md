# Nepal Earthquake 2015 — Shake Map

WorldWideView Rust data-source package for `arcgis.65eb771a4109.l0`.

ArcGIS FeatureServer layer 'Shake Map' from 'Nepal_Earthquake_2015'. Macroseismic intensity map for the April 25 2105 earthquake in Nepal

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65eb771a41094e1ea5b6c25d3cfae3cb
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/Nepal_Earthquake_2015/FeatureServer
- Layer: `Shake Map` (`esriGeometryPolygon`)
- Owner: `RRichman_EsriMedia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
