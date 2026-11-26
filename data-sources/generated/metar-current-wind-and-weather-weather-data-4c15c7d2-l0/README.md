# METAR - Current Wind and Weather — Weather Data

WorldWideView Rust data-source package for `arcgis.4c15c7d2f1c0.l0`.

ArcGIS FeatureServer layer 'Weather_Data' from 'METAR - Current Wind and Weather'. Current wind speed (in MPH) and other weather info for the United States. This view layer is refreshed hourly. Source is METAR and station data queried from the Aviation Weather Center. Open to everyone. No subscription required.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c15c7d2f1c04cb5a6e66d853c48d7b3
- Service: https://services.arcgis.com/THPojmskbjppDwMt/arcgis/rest/services/METAR_View_Layer/FeatureServer
- Layer: `Weather_Data` (`esriGeometryPoint`)
- Owner: `FME_AGO_Prod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
