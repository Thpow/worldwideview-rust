# Water Company: Water_Company

WorldWideView Rust data-source package for `arcgis.bcc8bab52cdb.l0`.

ArcGIS FeatureServer layer 'Water_Company' from 'Water Company'. Shows the area of the different sanitary districts within Wayne County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bcc8bab52cdb4709a3fc7187c8064e39
- Service: https://services5.arcgis.com/q2nSlChj7QgGTANO/arcgis/rest/services/Water_Company/FeatureServer
- Layer: `Water_Company` (`esriGeometryPolygon`)
- Owner: `WayneCountyNC-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
