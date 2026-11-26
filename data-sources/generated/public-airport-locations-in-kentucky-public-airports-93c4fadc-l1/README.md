# Public Airport Locations in Kentucky — Public Airports

WorldWideView Rust data-source package for `arcgis.93c4fadc75f9.l1`.

ArcGIS FeatureServer layer 'Public Airports' from 'Public Airport Locations in Kentucky'. This feature layer shows the current locations of those airports in Kentucky that are classified as public airports based on legislative and regulatory guidelines by the Kentucky Aviation Zoning Commission (KAZC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93c4fadc75f94543af025bc1fd33d075
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/Kentucky_Public_Airports/FeatureServer
- Layer: `Public Airports` (`esriGeometryPoint`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
