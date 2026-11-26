# 1985 Flood Data Ver1 — rainfalllines

WorldWideView Rust data-source package for `arcgis.337677726059.l0`.

ArcGIS FeatureServer layer 'rainfalllines' from '1985FloodDataVer1'. Data from the flood from Cheyenne, WY on August1st, 1985 Included: 1985 City Limits, Precipitation Totals, and Flood Extent

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3376777260594d01949cb7cc2fec9370
- Service: https://services1.arcgis.com/e5t4ywWgRBNUuDeU/arcgis/rest/services/1985FloodDataVer1/FeatureServer
- Layer: `rainfalllines` (`esriGeometryPolyline`)
- Owner: `jfisher773`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
