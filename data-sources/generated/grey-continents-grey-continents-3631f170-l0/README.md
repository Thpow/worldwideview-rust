# Grey continents

WorldWideView Rust data-source package for `arcgis.3631f170e3a8.l0`.

ArcGIS FeatureServer layer 'Grey_continents' from 'Grey continents'. Shows only the continents without borders nor country names

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3631f170e3a84670bc81e846dac9433f
- Service: https://services2.arcgis.com/supi6xDj3qduY1gn/arcgis/rest/services/Grey_continents/FeatureServer
- Layer: `Grey_continents` (`esriGeometryPolygon`)
- Owner: `nravalitera@wmo.int_WMO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
