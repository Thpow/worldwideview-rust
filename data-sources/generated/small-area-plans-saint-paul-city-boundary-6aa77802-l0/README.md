# Small Area Plans — Saint Paul City Boundary

WorldWideView Rust data-source package for `arcgis.6aa7780262b8.l0`.

ArcGIS FeatureServer layer 'Saint Paul City Boundary' from 'Small Area Plans'. This is the dataset to support the Small Area Plans map. Current as of March 1, 2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6aa7780262b846e29d2f677753484e01
- Service: https://services1.arcgis.com/9meaaHE3uiba0zr8/arcgis/rest/services/Small_Area_Plans_Map/FeatureServer
- Layer: `Saint Paul City Boundary` (`esriGeometryPolyline`)
- Owner: `Bob.Spaulding@ci.stpaul.mn.us_stpaul`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
