# Link to Recap — Recap Link

WorldWideView Rust data-source package for `arcgis.1c04af519c70.l0`.

ArcGIS FeatureServer layer 'Recap_Link' from 'Link to Recap'. This layer shows footprint boundaries and links to 3D files for facilities in King County Wastewater Treatment Division. It's consumed in Sewer Viewer web map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c04af519c704b8e98184d92fcf98a65
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/Boundary_LocationCode_shp/FeatureServer
- Layer: `Recap_Link` (`esriGeometryPolygon`)
- Owner: `oneilsh_kingcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
