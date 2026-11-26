# Crimes Intersections — Crimes

WorldWideView Rust data-source package for `arcgis.beda7cf2314c.l0`.

ArcGIS FeatureServer layer 'Crimes' from 'Crimes Intersections'. Map layer contains crimes snapped to the nearest intersection.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=beda7cf2314c4de8b8253612b6f088a8
- Service: https://services1.arcgis.com/WUqVDRuvIiIiH2Pl/arcgis/rest/services/Crimes_Intersections/FeatureServer
- Layer: `Crimes` (`esriGeometryPoint`)
- Owner: `madison.schettig@Allentownpa.gov_AllentownPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
