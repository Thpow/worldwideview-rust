# Wind and Solar Map View — Wind And Solar Projects

WorldWideView Rust data-source package for `arcgis.c47db17d9ad6.l0`.

ArcGIS FeatureServer layer 'Wind And Solar Projects' from 'Wind and Solar Map View'. This layer contains Wind and Solar project polygons and ATS Sections. This View filters some attributes out.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c47db17d9ad644539e0acbfb0fbabb07
- Service: https://services8.arcgis.com/vzb0eYZkDfQ4zR7N/arcgis/rest/services/Wind_and_Solar_Map_View/FeatureServer
- Layer: `Wind And Solar Projects` (`esriGeometryPolygon`)
- Owner: `Gerardo.Pirela_abutilcomm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
