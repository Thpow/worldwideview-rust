# MapNotes

WorldWideView Rust data-source package for `arcgis.7e3144249e1d.l0`.

ArcGIS FeatureServer layer 'MapNotes' from 'MapNotes'. This layer is used as a markup feature in Sewer Viewer web map and web app. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e3144249e1d4a5f914150c081425536
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/MapNotes/FeatureServer
- Layer: `MapNotes` (`esriGeometryPolyline`)
- Owner: `oneilsh_kingcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
