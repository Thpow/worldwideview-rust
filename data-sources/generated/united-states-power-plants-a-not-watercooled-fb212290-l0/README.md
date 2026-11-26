# United States Power Plants A — not watercooled

WorldWideView Rust data-source package for `arcgis.fb212290f33a.l0`.

ArcGIS FeatureServer layer 'not_watercooled' from 'United States Power Plants A'. This feature layer provides point data for the location of select types of power plants (Batteries, Geothermal, Pumped Storage, Solar, Wind, Other/Unspecified) in the United States. The data was obtained from the United States Department of Energy (DOE) Energy Information Agency (EIA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb212290f33a414a8289b2b8c872a87c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/not_watercooled/FeatureServer
- Layer: `not_watercooled` (`esriGeometryPoint`)
- Owner: `ncei_nidis_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
