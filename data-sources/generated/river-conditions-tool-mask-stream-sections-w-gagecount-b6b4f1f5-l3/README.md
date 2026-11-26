# River Conditions Tool — Stream Sections w GageCount

WorldWideView Rust data-source package for `arcgis.b6b4f1f55a4c.l3`.

ArcGIS FeatureServer layer 'Stream_Sections_w_GageCount' from 'River Conditions Tool: MASK'. This RCT mask map service supports the river conditions tool. Data creation involved input from watershed coordinators from the Upper Missouri Headwaters Basin, Upper Yellowstone, and compilation from USFWS R6 Science Applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6b4f1f55a4c449785ff54542c6132e1
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/Basins_Mask/FeatureServer
- Layer: `Stream_Sections_w_GageCount` (`esriGeometryPolyline`)
- Owner: `matthew_heller@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
