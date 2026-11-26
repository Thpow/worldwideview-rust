# Mariposa County Fire Stations: FireStations

WorldWideView Rust data-source package for `arcgis.44592e3f781e.l0`.

ArcGIS FeatureServer layer 'FireStations' from 'Mariposa County Fire Stations'. Point locations and attributes for fire stations in Mariposa County, California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44592e3f781e4072be45e33c5d2398f1
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/FireStations/FeatureServer
- Layer: `FireStations` (`esriGeometryPoint`)
- Owner: `bogren_MariposaCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
