# All BLM Case Recordation Products - NV — All BLM Case Recordation Products

WorldWideView Rust data-source package for `arcgis.0d2eef499621.l167`.

ArcGIS FeatureServer layer 'All BLM Case Recordation Products' from 'All BLM Case Recordation Products - NV'. This dataset represents all case recordation products that are Active, Authorized, Pending, Interim, Submitted, and Under Review in the MLRS database. If the points did not have a MTRS description they were removed. If MTRS description did not allow plotting in the center of the section then they were plotted in the center of the township where pos

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d2eef499621413b8d7935696bc3736b
- Service: https://services.arcgis.com/CXYUMoYknZtf5Qr3/arcgis/rest/services/All_BLM_Case_Recordation_Products/FeatureServer
- Layer: `All BLM Case Recordation Products` (`esriGeometryPoint`)
- Owner: `lmpatterson_NDOM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
