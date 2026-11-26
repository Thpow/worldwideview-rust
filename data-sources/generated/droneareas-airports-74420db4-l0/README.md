# DroneAreas — Airports

WorldWideView Rust data-source package for `arcgis.74420db4e3d7.l0`.

ArcGIS FeatureServer layer 'Airports' from 'DroneAreas'. Airports and 5 mile buffer areas around each airport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74420db4e3d741a0bc9687df92c7574e
- Service: https://services5.arcgis.com/YTApDBs0YanBdxkq/arcgis/rest/services/DroneAreas/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `DPotter@tampaairport.com_flytpa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
