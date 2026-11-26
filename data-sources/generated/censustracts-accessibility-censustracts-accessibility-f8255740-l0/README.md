# Census Tracts Accessibility

WorldWideView Rust data-source package for `arcgis.f825574038ce.l0`.

ArcGIS FeatureServer layer 'CensusTracts_Accessibility' from 'CensusTracts_Accessibility'. Updated with ACS Tables S1701, S2201, S2503, S2801, and DP04 2024 5-year estimates on 3/5/2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f825574038ce44aea78bb17681b91b77
- Service: https://services7.arcgis.com/Z0rixLlManVefxqY/arcgis/rest/services/CensusTracts_Accessibility/FeatureServer
- Layer: `CensusTracts_Accessibility` (`esriGeometryPolygon`)
- Owner: `veronica.daddio_njhealth`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
