# TSCLandRoads: Roads

WorldWideView Rust data-source package for `arcgis.52569b30f708.l0`.

ArcGIS FeatureServer layer 'Roads' from 'TSCLandRoads'. Tweed Shire Council Land parcels and roads for use in online mapping, web maps and Field Maps applications. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52569b30f7084b16a506b949e293cac3
- Service: https://services1.arcgis.com/KURAxOhGWn5RdCPg/arcgis/rest/services/TSCLandRoads/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `gis_tweed`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
