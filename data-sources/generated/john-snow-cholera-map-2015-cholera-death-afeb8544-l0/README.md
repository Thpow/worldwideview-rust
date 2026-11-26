# John Snow Cholera Map 2015 — Cholera Death

WorldWideView Rust data-source package for `arcgis.afeb8544c3c7.l0`.

ArcGIS FeatureServer layer 'Cholera Death' from 'John_Snow_Cholera_Map_2015'. GIS recreation of the analysis conducted by Dr. John Snow Map of the 1854 London Cholera Outbreak.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afeb8544c3c7447b9b30dbb788534783
- Service: https://services5.arcgis.com/NWbjzBxzNl4h6r1I/arcgis/rest/services/John_Snow_Cholera_Map_2015/FeatureServer
- Layer: `Cholera Death` (`esriGeometryPoint`)
- Owner: `jackson_1Topo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
