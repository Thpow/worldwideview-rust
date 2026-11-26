# Contours (1 ft)

WorldWideView Rust data-source package for `arcgis.672cdb53e350.l0`.

ArcGIS FeatureServer layer 'Contours (1 ft)' from 'Contours (1 ft)'. The purpose of this data is to show locations of one-foot contour data based off the 5/25/2018 LiDAR data collection flight for the City of Bozeman.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=672cdb53e3504660ad25644f7644d0dc
- Service: https://gisweb.bozeman.net/arcgis/rest/services/Open_Data/Contours/FeatureServer
- Layer: `Contours (1 ft)` (`esriGeometryPolyline`)
- Owner: `Bozeman_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
