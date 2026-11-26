# WA County Boundaries — Ch3 Ownership WA

WorldWideView Rust data-source package for `arcgis.6425239e0b53.l0`.

ArcGIS FeatureServer layer 'Ch3OwnershipWA' from 'WA_CountyBoundaries'. FIA 2015 Washington, county boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6425239e0b5343899e70a56b9d555cf7
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/WA_CountyBoundaries/FeatureServer
- Layer: `Ch3OwnershipWA` (`esriGeometryPolygon`)
- Owner: `USFS_PNW_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
