# Hospital Districts — Hospital Commissioner District

WorldWideView Rust data-source package for `arcgis.08db1db9efff.l0`.

ArcGIS FeatureServer layer 'HospitalCommissionerDistrict' from 'Hospital Districts'. Polygons depicting the Public Hospital Districts of Grant County, Washington. Polygons depicting the Public Hospital Commissioner Districts of Grant County, Washington.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08db1db9efff4de2a6e0becb3c6f9b06
- Service: https://services2.arcgis.com/hQZvdtFxRzJpMtdS/arcgis/rest/services/Hospital_Districts/FeatureServer
- Layer: `HospitalCommissionerDistrict` (`esriGeometryPolygon`)
- Owner: `Admin_GrantCoWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
