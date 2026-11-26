# Business Revitalization Zones — ADM BUS REV ZONE

WorldWideView Rust data-source package for `arcgis.ea43a3fcb95b.l0`.

ArcGIS FeatureServer layer 'ADM_BUS_REV_ZONE' from 'Business Revitalization Zones'. Polygon set representing Calgary Business Revitalization Zones (BRZ). The mission of a BRZ is to promote, improve and create a more pleasant environment in which to shop, do business, and live.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea43a3fcb95b4f81acf574d6d7ad9246
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Business_Revitalization_Zones/FeatureServer
- Layer: `ADM_BUS_REV_ZONE` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
