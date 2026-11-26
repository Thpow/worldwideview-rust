# MaineNAP Marsh Migration — Current Tidal Marshes

WorldWideView Rust data-source package for `arcgis.50284f16bcf7.l1`.

ArcGIS FeatureServer layer 'Current Tidal Marshes' from 'MaineNAP Marsh Migration'. These seven datasets identify non-tidal lands within existing tidal estuaries that could be inundated and facilitate the development of new areas of tidal marsh if sea level rises by 0, 1.2, 1.6, 3.9, 6.1, 8.8, or 10.9 feet above current highest astronomical tide (HAT). The primary purpose of these data is to enable appropriate land use planning fo

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50284f16bcf7430e98f9a6688aea57db
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/Marsh_Migration/FeatureServer
- Layer: `Current Tidal Marshes` (`esriGeometryPolygon`)
- Owner: `Abby.Stepanauskas@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
