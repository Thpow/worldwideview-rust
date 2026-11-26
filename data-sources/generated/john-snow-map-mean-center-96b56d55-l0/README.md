# John Snow Map — Mean Center

WorldWideView Rust data-source package for `arcgis.96b56d55d213.l0`.

ArcGIS FeatureServer layer 'Mean Center' from 'John_Snow_Map'. A dataset and Map Document to accompany a tutorial on point pattern analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96b56d55d21348609b9dec3d631c16c5
- Service: https://services1.arcgis.com/7uJv7I3kgh2y7Pe0/arcgis/rest/services/John_Snow_Map/FeatureServer
- Layer: `Mean Center` (`esriGeometryPoint`)
- Owner: `yalemaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
