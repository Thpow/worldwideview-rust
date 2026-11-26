# Cedar City Zoning — City Limits

WorldWideView Rust data-source package for `arcgis.b7a4e83b1dac.l0`.

ArcGIS FeatureServer layer 'City_Limits' from 'CedarCityZoning'. Cedar City Zoning

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7a4e83b1dac4f5eb243b5cead167a3d
- Service: https://services9.arcgis.com/VNuhornHiZVI8AVM/arcgis/rest/services/Cedar_City_Zoning/FeatureServer
- Layer: `City_Limits` (`esriGeometryPolygon`)
- Owner: `CedarCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
