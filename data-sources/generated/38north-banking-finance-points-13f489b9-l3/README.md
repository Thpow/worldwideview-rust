# 38North — Banking Finance Points

WorldWideView Rust data-source package for `arcgis.13f489b908b3.l3`.

ArcGIS FeatureServer layer 'Banking_Finance_Points' from '38North'. Master hosted feature layer with sync capabilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13f489b908b34014b990a3c5df5ddb12
- Service: https://services7.arcgis.com/1zMvnKPOaJL3HeC7/arcgis/rest/services/38North/FeatureServer
- Layer: `Banking_Finance_Points` (`esriGeometryPoint`)
- Owner: `38NorthMKae`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
