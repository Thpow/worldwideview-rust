# District Plan Airport Runway

WorldWideView Rust data-source package for `arcgis.12288f64f74b.l0`.

ArcGIS FeatureServer layer 'Airport Runway' from 'District Plan Airport Runway'. Airport Runway layer from the 2013 Operative Kaipara District Plan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12288f64f74b4ab9896068520c353756
- Service: https://services9.arcgis.com/DUYVFPAJ5YcaFDs0/arcgis/rest/services/District_Plan_Airport_Runway/FeatureServer
- Layer: `Airport Runway` (`esriGeometryPolygon`)
- Owner: `kdc_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
