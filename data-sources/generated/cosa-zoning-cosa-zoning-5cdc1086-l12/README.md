# CoSA Zoning

WorldWideView Rust data-source package for `arcgis.5cdc1086f575.l12`.

ArcGIS FeatureServer layer 'COSA_Zoning' from 'CoSA Zoning'. San Antonio zoning regulations govern land use, building types, and development standards across various districts, with specific rules for residential, commercial, industrial, and overlay areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cdc1086f57541e892154eb8e6e86782
- Service: https://services.arcgis.com/g1fRTDLeMgspWrYp/arcgis/rest/services/COSA_Zoning/FeatureServer
- Layer: `COSA_Zoning` (`esriGeometryPolygon`)
- Owner: `CoSAGIS_Opendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
