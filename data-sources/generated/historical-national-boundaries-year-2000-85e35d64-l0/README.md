# Historical National Boundaries — Year 2000

WorldWideView Rust data-source package for `arcgis.85e35d64d67f.l0`.

ArcGIS FeatureServer layer 'Year_2000' from 'Historical National Boundaries'. Historical national boundaries for key years in history, including 1800, 1914, 1918, 1939, 1945, 1970, 1990, and 2000.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85e35d64d67f425c94ebca45dad6568a
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Historic_National_Boundaries_NEW/FeatureServer
- Layer: `Year_2000` (`esriGeometryPolygon`)
- Owner: `University_of_Minnesota`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
