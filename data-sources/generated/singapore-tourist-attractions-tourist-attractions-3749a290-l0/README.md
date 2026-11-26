# Singapore Tourist Attractions

WorldWideView Rust data-source package for `arcgis.3749a2907053.l0`.

ArcGIS FeatureServer layer 'Tourist Attractions' from 'Singapore Tourist Attractions'. A feature class that contains popular tourist attractions in Singapore.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3749a29070534d6799b65f3aadc337dd
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Tourist_Attractions/FeatureServer
- Layer: `Tourist Attractions` (`esriGeometryPoint`)
- Owner: `ArcGIS_Tutorials`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
