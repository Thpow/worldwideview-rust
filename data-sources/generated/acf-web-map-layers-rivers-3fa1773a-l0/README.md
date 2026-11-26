# ACF Layers — Rivers

WorldWideView Rust data-source package for `arcgis.3fa1773a61c2.l0`.

ArcGIS FeatureServer layer 'Rivers' from 'ACF Web Map Layers'. Layers for Apalachicola, Chattahoochee, and Flint (ACF) River Basin Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fa1773a61c24043899b812321cc3447
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/ACF_Map_Tab1_WFL1/FeatureServer
- Layer: `Rivers` (`esriGeometryPolyline`)
- Owner: `Rocky.Bilotta_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
