# CA Counties and Offshore Areas of Interest — CA Counties and Offshore AOI

WorldWideView Rust data-source package for `arcgis.698b4fbb446c.l2`.

ArcGIS FeatureServer layer 'CA_Counties_and_Offshore_AOI' from 'CA Counties and Offshore Areas of Interest'. California Counties and NWS Offshore Warning Areas used to define earthquake impacts for situational awareness. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=698b4fbb446c49ed9d6b5dbc36784f7e
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CA_Counties_and_Offshore_Areas_of_Interest/FeatureServer
- Layer: `CA_Counties_and_Offshore_AOI` (`esriGeometryPolygon`)
- Owner: `Hans.Frederiksen@CalOES.ca.gov_CalEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
