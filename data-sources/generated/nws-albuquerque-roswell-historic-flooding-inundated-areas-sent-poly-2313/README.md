# NWS Albuquerque - Roswell Historic Flooding - Inundated Areas — Sent Poly

WorldWideView Rust data-source package for `arcgis.2313b2c266dc.l0`.

ArcGIS FeatureServer layer 'Sent_Poly' from 'NWS Albuquerque - Roswell Historic Flooding - Inundated Areas'. Inferred and derived areas of inundation and flooding by October 21st from the historic Roswell flooding event on October 18th. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2313b2c266dc4e69b8e105d758869e30
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Sent_Poly/FeatureServer
- Layer: `Sent_Poly` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
