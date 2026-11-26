# Engineering Basemap — pump stations

WorldWideView Rust data-source package for `arcgis.9e88fe322874.l0`.

ArcGIS FeatureServer layer 'pump_stations' from 'Engineering_Basemap'. Engineering basemap for Contractor use

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e88fe3228744ee2bfdbfa9d60411a80
- Service: https://services5.arcgis.com/ixWnd9c3gwqSeniI/arcgis/rest/services/Engineering_Basemap/FeatureServer
- Layer: `pump_stations` (`esriGeometryPoint`)
- Owner: `madapala_ptcgis2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
