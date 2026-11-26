# Ward Boundaries — WhitbyWard

WorldWideView Rust data-source package for `arcgis.31ab4780b412.l0`.

ArcGIS FeatureServer layer 'WhitbyWard' from 'Ward Boundaries'. The Town of Whitby Ward Boundary feature layer displays a spatial representation of the ward boundaries within the town's boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31ab4780b412445db594aaadc2bf0de2
- Service: https://services5.arcgis.com/ATdLnvuMRJk8AGkQ/arcgis/rest/services/WhitbyWard/FeatureServer
- Layer: `WhitbyWard` (`esriGeometryPolygon`)
- Owner: `WhitbyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
