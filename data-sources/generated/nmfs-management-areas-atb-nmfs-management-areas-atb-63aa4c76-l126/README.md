# NMFS Management Areas ATB

WorldWideView Rust data-source package for `arcgis.63aa4c76020d.l126`.

ArcGIS FeatureServer layer 'NMFS_Management_Areas_ATB' from 'NMFS Management Areas ATB'. This dataset represents current fishery management areas for the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63aa4c76020d4b7385c40f31ebc02e7a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NMFS_Management_Areas_ATB/FeatureServer
- Layer: `NMFS_Management_Areas_ATB` (`esriGeometryPolygon`)
- Owner: `Tim.Haverland_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
