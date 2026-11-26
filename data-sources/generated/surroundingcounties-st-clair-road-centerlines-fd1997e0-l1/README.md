# Surrounding Counties — St Clair road centerlines

WorldWideView Rust data-source package for `arcgis.fd1997e0f119.l1`.

ArcGIS FeatureServer layer 'St_Clair_road_centerlines' from 'SurroundingCounties'. Randolph County surrounding counties centerline and a outline

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd1997e0f1194699af398c07119db567
- Service: https://services5.arcgis.com/pweYHqdOby1TE9DD/arcgis/rest/services/SurroundingCounties/FeatureServer
- Layer: `St_Clair_road_centerlines` (`esriGeometryPolyline`)
- Owner: `phubbard@randolphco.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
