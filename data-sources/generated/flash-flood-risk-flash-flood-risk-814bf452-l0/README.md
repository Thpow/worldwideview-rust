# Flash Flood Risk

WorldWideView Rust data-source package for `arcgis.814bf452124e.l0`.

ArcGIS FeatureServer layer 'Flash Flood Risk' from 'Flash Flood Risk'. Potential for flooding based on recent heavy rainfall and predicted heavy rainfall for the next 2 hours for the continental U.S.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=814bf452124e40dcb3087ed165cb6047
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/Flash_Flood_Risk/FeatureServer
- Layer: `Flash Flood Risk` (`esriGeometryPolygon`)
- Owner: `baron.marketing`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
