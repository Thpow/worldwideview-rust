# RDC Utilities — RDC Wastewater Points

WorldWideView Rust data-source package for `arcgis.e1895d4c0320.l3`.

ArcGIS FeatureServer layer 'RDC Wastewater Points' from 'RDC Utilities'. Locations and attributes of Wastewater, Stormwater and Water Supply utilities within the Rangitīkei District Council utility network.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1895d4c03204c3594affe027667a273
- Service: https://services8.arcgis.com/rH83DoI7Xdq2nG28/arcgis/rest/services/RDC_Utilities/FeatureServer
- Layer: `RDC Wastewater Points` (`esriGeometryPoint`)
- Owner: `rdc.publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
