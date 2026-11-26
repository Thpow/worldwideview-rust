# Village — Villages

WorldWideView Rust data-source package for `arcgis.361ca1eb30df.l0`.

ArcGIS FeatureServer layer 'Villages' from 'Village'. The Villages Layer created for Guyana is a geospatial dataset that defines the locations, boundaries, and key attributes of villages and neighbourhoods across the country. This layer provides a comprehensive overview of the coastal and inland indigenous village settlements. Population is included for some areas. This data was compiled using data fr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=361ca1eb30df4af2bbe85c7af78919b8
- Service: https://services5.arcgis.com/Rh3p6jlaIKVa2VfP/arcgis/rest/services/Villages/FeatureServer
- Layer: `Villages` (`esriGeometryPolygon`)
- Owner: `oneilkab_ENetGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
