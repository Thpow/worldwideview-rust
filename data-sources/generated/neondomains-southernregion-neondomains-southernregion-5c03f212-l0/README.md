# NEONDomains Southern Region

WorldWideView Rust data-source package for `arcgis.5c03f2121097.l0`.

ArcGIS FeatureServer layer 'NEONDomains_SouthernRegion' from 'NEONDomains_SouthernRegion'. This map depicts the NEON (National Ecological Observatory Network) domain boundaries within Region 8.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c03f21210974be3b8ac59209c0745e7
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NEONDomains_SouthernRegion/FeatureServer
- Layer: `NEONDomains_SouthernRegion` (`esriGeometryPolygon`)
- Owner: `USFS_SouthernResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
