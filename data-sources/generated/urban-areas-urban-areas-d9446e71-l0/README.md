# Urban Areas: Urban Areas

WorldWideView Rust data-source package for `arcgis.d9446e719ee3.l0`.

ArcGIS FeatureServer layer 'Urban Areas' from 'Urban Areas'. Adjusted Urban Area Boundaries based on the 2020 Census

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9446e719ee3424588d793c841218376
- Service: https://services6.arcgis.com/RBtoEUQ2lmN0K3GY/arcgis/rest/services/Urban_Areas/FeatureServer
- Layer: `Urban Areas` (`esriGeometryPolygon`)
- Owner: `OKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
