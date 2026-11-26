# outputLayer

WorldWideView Rust data-source package for `arcgis.e7f94970c2e8.l0`.

ArcGIS FeatureServer layer 'outputLayer' from 'Heat-Related Emergency Calls by Census Tract (2017–2025), Pima County'. This feature layer displays total heat-related emergency calls aggregated by U.S. Census tract in Pima County, Arizona, for the years 2017 through 2025. Data are symbolized into five categories to illustrate relative heat burden across the county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7f94970c2e841e596430b3a55400eac
- Service: https://services3.arcgis.com/9coHY2fvuFjG9HQX/arcgis/rest/services/CensusTracts_HeatCalls_2017_2025_v2/FeatureServer
- Layer: `outputLayer` (`esriGeometryPolygon`)
- Owner: `Karina.MartinezMolina@tucsonaz.gov_cotgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
