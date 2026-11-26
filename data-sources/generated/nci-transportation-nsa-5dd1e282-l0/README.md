# NCI — Transportation NSA

WorldWideView Rust data-source package for `arcgis.5dd1e282c09a.l0`.

ArcGIS FeatureServer layer 'Transportation_NSA' from 'NCI'. NCI data by category for the NCI Data Point Explorer Storymap Collection. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5dd1e282c09a4bbe856d9d948e06baa7
- Service: https://services2.arcgis.com/XkZ90iCdbTJ9oNXl/arcgis/rest/services/NCI/FeatureServer
- Layer: `Transportation_NSA` (`esriGeometryPolygon`)
- Owner: `CityofTulsaGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
