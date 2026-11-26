# AT&T

WorldWideView Rust data-source package for `arcgis.d323b0026abb.l19`.

ArcGIS FeatureServer layer 'AT&T' from 'Letters_of_Intent_07082022_WFL1'. Updated for July 8th release

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d323b0026abb4c6db5e480c21f212cc3
- Service: https://services7.arcgis.com/ecupH7bxameyeamw/arcgis/rest/services/Letters_of_Intent_07082022_WFL1/FeatureServer
- Layer: `AT&T` (`esriGeometryPolygon`)
- Owner: `jschmaljohn@ctcnet.us_adeca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
