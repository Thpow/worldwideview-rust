# Snow Plowing Status — PlowRoute

WorldWideView Rust data-source package for `arcgis.a437d7bac9eb.l0`.

ArcGIS FeatureServer layer 'PlowRoute' from 'Snow Plowing Status'. Map showing snow plowing progress within the City of Lansing, MI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a437d7bac9eb488686fcb90b6be70bfe
- Service: https://services1.arcgis.com/pNPbgWy7hpfFGWoZ/arcgis/rest/services/Snow_Plowing_Progress_Map/FeatureServer
- Layer: `PlowRoute` (`esriGeometryPolygon`)
- Owner: `amiller77`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
