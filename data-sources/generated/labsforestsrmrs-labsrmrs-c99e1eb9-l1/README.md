# Labs Forests RMRS — LabsRMRS

WorldWideView Rust data-source package for `arcgis.c99e1eb9b03c.l1`.

ArcGIS FeatureServer layer 'LabsRMRS' from 'LabsForestsRMRS'. A Hosted Feature Layer that contains the USFS Rocky Mountain Research Station area that includes point locations for labs and polygons of Experimental Forests boundaires located within the Station.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c99e1eb9b03c4b21bc71c42973f128a6
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/LabsForestsRMRS/FeatureServer
- Layer: `LabsRMRS` (`esriGeometryPoint`)
- Owner: `USFSRMResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
