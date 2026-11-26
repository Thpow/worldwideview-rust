# Modified Districts

WorldWideView Rust data-source package for `arcgis.2a0de5d76b72.l2`.

ArcGIS FeatureServer layer 'Modified Districts' from 'Modified Districts'. Modified Police Districts to reflect the changes to MP incorporating General Ridge Golf Course and Signal Hill Park. Modified 8/12/2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a0de5d76b724b089e84e82605e68b75
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/Modified_Districts/FeatureServer
- Layer: `Modified Districts` (`esriGeometryPolygon`)
- Owner: `PrinceWilliamCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
