# Yosemite National Park - No Camping Area - Open Data — No Camping Area

WorldWideView Rust data-source package for `arcgis.2810bb035614.l0`.

ArcGIS FeatureServer layer 'No Camping Area' from 'Yosemite National Park - No Camping Area - Open Data'. Areas where dispersed camping is not permitted in Yosemite National Park. Camping is permitted only at designated campgrounds within the no camping area. Includes area where dispersed camping is not permitted during the winter months, when Glacier Point Road, Tioga Road and/or Mariposa Grove Road are closed for the season due to winter conditions. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2810bb03561440a98f3a9761dcf11653
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YOSE_NoCampingArea/FeatureServer
- Layer: `No Camping Area` (`esriGeometryPolygon`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
