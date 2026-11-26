# Place Name AppID 0000 — Place Name

WorldWideView Rust data-source package for `arcgis.6540599190eb.l0`.

ArcGIS FeatureServer layer 'Place Name' from 'Place Name AppID_0000'. This layer is showing a places within the City of Kawartha Lakes as per the official settlements area for hamlet and urban place types, and localities and historic localities for other known places within CKL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6540599190eb46bab780f7e35520f6af
- Service: https://services3.arcgis.com/RQBDTPtsbT0jebs7/arcgis/rest/services/Place_Name_AGOL/FeatureServer
- Layer: `Place Name` (`esriGeometryPoint`)
- Owner: `ckl_agol_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
