# Zoning Overlays Hub — Gaming Overlay

WorldWideView Rust data-source package for `arcgis.e66482fdcbdc.l1`.

ArcGIS FeatureServer layer 'GamingOverlay' from 'Zoning_Overlays_Hub'. Feature layer containing the current City of Reno Zoning Overlays and Overlay Subplans. Available for download from City of Reno GIS Open Data Hub at https://data-cityofreno.opendata.arcgis.com

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e66482fdcbdc4587948491843efb28e9
- Service: https://services5.arcgis.com/RjM4BJrv5ZkqP4XC/arcgis/rest/services/Zoning_Overlays_Hub/FeatureServer
- Layer: `GamingOverlay` (`esriGeometryPolygon`)
- Owner: `gisadmin_cityofreno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
