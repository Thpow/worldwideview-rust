# Transportation (Roads and Railroads) — Primary Roads Interstates 5M scale

WorldWideView Rust data-source package for `arcgis.f42ecc08a363.l0`.

ArcGIS FeatureServer layer 'Primary_Roads_Interstates_5M_scale' from 'Transportation (Roads and Railroads)'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays primary roads, secondary roads, local roads and railroads in the United States. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f42ecc08a3634182b8678514af35fac3
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Transportation_v1/FeatureServer
- Layer: `Primary_Roads_Interstates_5M_scale` (`esriGeometryPolyline`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
