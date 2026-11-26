# Road Temp Reporter view — Temperature Collection

WorldWideView Rust data-source package for `arcgis.e30f7d56508e.l0`.

ArcGIS FeatureServer layer 'TemperatureCollection' from 'Road Temp Reporter view'. Public View Layer for displaying road surface temperatures during emergency event.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e30f7d56508e4f7faab20df19bb8a6ef
- Service: https://services5.arcgis.com/buITjRsK0rZsAXbQ/arcgis/rest/services/Road_Temperature_Reporter_(Edit_Layer)_view/FeatureServer
- Layer: `TemperatureCollection` (`esriGeometryPoint`)
- Owner: `Kayden.Pyke@sandyspringsga.gov_COSS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
