# Parks: Parks

WorldWideView Rust data-source package for `arcgis.b3047674f3f0.l0`.

ArcGIS FeatureServer layer 'Parks' from 'Parks'. To show existing parks within the City of Sacramento, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3047674f3f04a759c484fe5208faf6c
- Service: https://services5.arcgis.com/54falWtcpty3V47Z/arcgis/rest/services/Parks/FeatureServer
- Layer: `Parks` (`esriGeometryPolygon`)
- Owner: `Publisher_SacCity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
