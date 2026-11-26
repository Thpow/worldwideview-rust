# BMAP Business Locations

WorldWideView Rust data-source package for `arcgis.c4e0f9b67190.l0`.

ArcGIS FeatureServer layer 'BMAP_BUSINESS_LOCATIONS' from 'Business Locations'. All active business licences. Home occupancy locations are rolled up to the Community level to protect the privacy of the business operator.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4e0f9b671904a3cb517398e5979de40
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/BMAP_Business_Locations/FeatureServer
- Layer: `BMAP_BUSINESS_LOCATIONS` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
