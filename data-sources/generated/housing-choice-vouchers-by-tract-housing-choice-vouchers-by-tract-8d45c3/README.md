# Housing Choice Vouchers by Tract

WorldWideView Rust data-source package for `arcgis.8d45c34f7f64.l0`.

ArcGIS FeatureServer layer 'Housing Choice Vouchers by Tract' from 'Housing Choice Vouchers by Tract'. This service provides spatial data and information for Housing Choice Voucher (HCV) recipients aggregated to 2020 U.S. Census Tract geography. The HCV Program assists very low-income families, the elderly, and the disabled in obtaining decent, safe, and sanitary housing in the private market. Public Housing Authorities (PHAs) receive federal funds 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d45c34f7f64433586ef6a448d00ca12
- Service: https://services.arcgis.com/VTyQ9soqVukalItT/arcgis/rest/services/Housing_Choice_Vouchers_by_Tract/FeatureServer
- Layer: `Housing Choice Vouchers by Tract` (`esriGeometryPolygon`)
- Owner: `HUD.Official.Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
