# SewerBoundary: SewerBoundary

WorldWideView Rust data-source package for `arcgis.872d3afa633a.l0`.

ArcGIS FeatureServer layer 'SewerBoundary' from 'SewerBoundary'. Sewer Boundaries in White House Utility Districts, TN water service area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=872d3afa633a45cfa2fd7b5867259e8e
- Service: https://services3.arcgis.com/y41PQvpjHC94oJcz/arcgis/rest/services/SewerBoundary/FeatureServer
- Layer: `SewerBoundary` (`esriGeometryPolygon`)
- Owner: `WHUD_PUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
