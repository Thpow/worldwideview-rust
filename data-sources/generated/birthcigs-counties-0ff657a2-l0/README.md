# BirthCigs — Counties

WorldWideView Rust data-source package for `arcgis.0ff657a22860.l0`.

ArcGIS FeatureServer layer 'Counties' from 'BirthCigs'. Percent of births to mothers who smoked cigarettes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ff657a2286044b0bbdfad5780477fc3
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/BirthCigs/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `Rodney.GARLAND_OHA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
