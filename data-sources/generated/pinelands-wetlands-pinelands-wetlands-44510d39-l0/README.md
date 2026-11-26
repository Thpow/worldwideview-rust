# Pinelands Wetlands

WorldWideView Rust data-source package for `arcgis.44510d394a59.l0`.

ArcGIS FeatureServer layer 'Pinelands_Wetlands' from 'Pinelands Wetlands'. The data set will provide New Jersey Pinelands Commission (NJPC) workers the ability to estimate the location of wetlands and hydric soils as defined by the New Jersey Pinelands Comprehensive Management Plan throughout the Pinelands Management Areas (PMA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44510d394a5949bab46439c6fdff2721
- Service: https://services1.arcgis.com/nCm6SZaiGMuGX35l/arcgis/rest/services/Pinelands_Wetlands/FeatureServer
- Layer: `Pinelands_Wetlands` (`esriGeometryPolygon`)
- Owner: `NJPinelands`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
