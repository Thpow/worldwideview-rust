# Water — Rivers, Streams and Drains

WorldWideView Rust data-source package for `arcgis.2621411adf41.l1`.

ArcGIS FeatureServer layer 'Rivers, Streams and Drains' from 'Water'. This is a representation of the water features in Montcalm County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2621411adf4142e492eaa75310b7cf47
- Service: https://services6.arcgis.com/GJ2uZAPsEvtmqpe1/arcgis/rest/services/Water/FeatureServer
- Layer: `Rivers, Streams and Drains` (`esriGeometryPolyline`)
- Owner: `mattwoolford`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
