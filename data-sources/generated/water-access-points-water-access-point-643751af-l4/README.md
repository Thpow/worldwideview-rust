# Water Access Points — Water Access Point

WorldWideView Rust data-source package for `arcgis.643751af512b.l4`.

ArcGIS FeatureServer layer 'Water Access Point' from 'Water Access Points'. Location of various types of water access points in the CSRD.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=643751af512b4614acc98f59a9851c32
- Service: https://services5.arcgis.com/wjH30HL7rqC55zVw/arcgis/rest/services/Water_Access_Points/FeatureServer
- Layer: `Water Access Point` (`esriGeometryPoint`)
- Owner: `ColumbiaShuswap_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
